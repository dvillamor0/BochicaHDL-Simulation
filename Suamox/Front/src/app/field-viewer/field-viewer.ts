import { AfterViewInit, ChangeDetectionStrategy, Component, ElementRef, NgZone, OnDestroy, ViewChild, inject } from '@angular/core';
import * as THREE from 'three';
import { packForData3DTexture, type Volume3D } from './raymarch';

/**
 * Visor 3D de campos -- envuelve en Three.js el algoritmo de
 * raymarching que ya se validó en raymarch.ts/raymarch.spec.ts (12
 * tests, incluidos 4 contra datos REALES de la simulación de la
 * compuerta AND, no sintéticos).
 *
 * El fragment shader de abajo es una TRADUCCIÓN DIRECTA de
 * `sampleVolumeTrilinear` + `transferFunction` + `raymarch` de
 * raymarch.ts -- misma estructura, mismos nombres de variables donde
 * es razonable, para que quede trazable que no es un algoritmo nuevo
 * sin probar, es el mismo álgebra ya verificada, ahora en GLSL en vez
 * de TypeScript. No se pudo ejecutar este shader en un WebGL real en
 * el entorno donde se escribió (sin navegador/GPU) -- ver
 * docs/PATCH_NOTES para la limitación honesta y el siguiente paso
 * (validar visualmente en un navegador real, comparando contra la
 * imagen de referencia generada con los mismos datos).
 */
@Component({
  selector: 'app-field-viewer',
  standalone: true,
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `<div #canvasHost class="field-viewer-host"></div>`,
  styles: [`.field-viewer-host { width: 100%; height: 320px; background: #000; }`],
})
export class FieldViewerComponent implements AfterViewInit, OnDestroy {
  @ViewChild('canvasHost', { static: true }) canvasHost!: ElementRef<HTMLDivElement>;
  private ngZone = inject(NgZone);

  private renderer?: THREE.WebGLRenderer;
  private animationId?: number;

  ngAfterViewInit(): void {
    // Loop de render fuera de Angular (ver H4.1 del plan de
    // arquitectura v2): requestAnimationFrame no debe disparar
    // detección de cambios de Angular en cada frame.
    this.ngZone.runOutsideAngular(() => this.initScene());
  }

  /** Carga un volumen real (mismo tipo `Volume3D` que ya prueba
   * raymarch.spec.ts) y lo sube como Data3DTexture. Se llama desde
   * fuera con los datos que produce el backend real (vía TauriService,
   * Channel binario -- ver plan de arquitectura v2, H3.9) en vez de
   * datos de archivo estáticos como en el test. */
  loadVolume(volume: Volume3D): void {
    const packed = packForData3DTexture(volume);
    const [nx, ny, nz] = volume.dims;
    const texture = new THREE.Data3DTexture(packed, nx, ny, nz);
    texture.format = THREE.RedFormat;
    texture.type = THREE.FloatType;
    texture.minFilter = THREE.LinearFilter;
    texture.magFilter = THREE.LinearFilter;
    texture.needsUpdate = true;

    if (this.material) {
      this.material.uniforms['uField'].value = texture;
      this.material.uniforms['uMaxIntensity'].value = Math.max(...Array.from(packed));
    }
  }

  private material?: THREE.ShaderMaterial;
  private webglAvailable = true;

  private initScene(): void {
    const host = this.canvasHost.nativeElement;
    const width = host.clientWidth || 400;
    const height = host.clientHeight || 320;

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(50, width / height, 0.01, 100);
    camera.position.set(1.5, 1.2, 1.8);
    camera.lookAt(0, 0, 0);

    // Hallazgo real de esta ronda: sin WebGL disponible (entorno de
    // test sin navegador, o un usuario con WebGL deshabilitado/no
    // soportado), el constructor de WebGLRenderer lanza -- degradar con
    // gracia en vez de que caiga toda la aplicación es tanto una
    // corrección de test como una práctica de producción real.
    try {
      this.renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    } catch (err) {
      this.webglAvailable = false;
      const msg = document.createElement('div');
      msg.className = 'webgl-unavailable';
      msg.textContent = 'WebGL no disponible en este entorno -- no se puede renderizar el visor 3D de campos.';
      host.appendChild(msg);
      return;
    }
    this.renderer.setSize(width, height);
    host.appendChild(this.renderer.domElement);

    // Volumen placeholder vacío hasta que loadVolume() suba datos reales.
    const emptyData = new Float32Array(2 * 2 * 2);
    const placeholderTexture = new THREE.Data3DTexture(emptyData, 2, 2, 2);
    placeholderTexture.format = THREE.RedFormat;
    placeholderTexture.type = THREE.FloatType;
    placeholderTexture.needsUpdate = true;

    this.material = new THREE.ShaderMaterial({
      uniforms: {
        uField: { value: placeholderTexture },
        uMaxIntensity: { value: 1.0 },
        uSteps: { value: 96 },
      },
      vertexShader: /* glsl */ `
        varying vec3 vLocalPos;
        void main() {
          vLocalPos = position + 0.5; // caja [-0.5,0.5]^3 -> [0,1]^3
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }
      `,
      fragmentShader: /* glsl */ `
        precision highp float;
        precision highp sampler3D;
        uniform sampler3D uField;
        uniform float uMaxIntensity;
        uniform int uSteps;
        varying vec3 vLocalPos;

        // Traducción directa de transferFunction() en raymarch.ts.
        vec4 transferFunction(float t) {
          float r = min(1.0, t * 2.2);
          float g = min(1.0, max(0.0, (t - 0.35) * 1.8));
          float b = min(1.0, max(0.0, (t - 0.75) * 4.0));
          float a = t;
          return vec4(r, g, b, a);
        }

        void main() {
          // Rayo desde la cámara hasta este punto de la superficie de
          // la caja, continuando hacia adentro -- misma idea que
          // origin+direction en raymarch() de raymarch.ts.
          vec3 rayDir = normalize(vLocalPos - (cameraPosition - vec3(0.0)));
          vec3 p = vLocalPos;
          vec4 acc = vec4(0.0);
          float stepSize = 1.0 / float(uSteps);

          for (int i = 0; i < 256; i++) {
            if (i >= uSteps) break;
            if (p.x < 0.0 || p.x > 1.0 || p.y < 0.0 || p.y > 1.0 || p.z < 0.0 || p.z > 1.0) break;

            float raw = texture(uField, p).r;
            float norm = uMaxIntensity > 0.0 ? raw / uMaxIntensity : 0.0;
            vec4 c = transferFunction(norm);

            float oneMinusA = 1.0 - acc.a;
            acc.rgb += oneMinusA * c.a * c.rgb;
            acc.a += oneMinusA * c.a;

            if (acc.a > 0.98) break;
            p += rayDir * stepSize;
          }

          gl_FragColor = acc;
        }
      `,
      transparent: true,
      side: THREE.BackSide,
    });

    const geometry = new THREE.BoxGeometry(1, 1, 1);
    const mesh = new THREE.Mesh(geometry, this.material);
    scene.add(mesh);

    const animate = () => {
      this.animationId = requestAnimationFrame(animate);
      mesh.rotation.y += 0.003;
      this.renderer!.render(scene, camera);
    };
    animate();
  }

  ngOnDestroy(): void {
    if (this.animationId) cancelAnimationFrame(this.animationId);
    this.renderer?.dispose();
  }
}
