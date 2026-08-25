/**
 * Algoritmo de raymarching volumétrico en TypeScript puro -- SIN
 * dependencia de WebGL/Three.js/DOM. Misma estrategia que se usó para
 * el backend GPU (crates/cochavira-core/src/kernel/gpu_tiling_emulation.rs):
 * el álgebra del algoritmo no depende de la tecnología de ejecución, así
 * que se implementa y prueba aquí, en un entorno que SÍ puedo ejecutar
 * (Node/vitest), contra datos REALES de simulación (no sintéticos) --
 * y solo después se envuelve en un fragment shader/Three.js real, con
 * mucha más confianza de que el álgebra en sí ya está bien.
 *
 * Esto es exactamente lo que haría el fragment shader de raymarching
 * documentado en el plan de arquitectura original (Fase 3, viewport):
 * por cada rayo, avanzar en pasos por el volumen, muestrear la
 * intensidad de campo en cada punto, acumular color/opacidad con una
 * función de transferencia, y detenerse si la opacidad acumulada satura.
 */

export interface Volume3D {
  dims: [number, number, number]; // [nx, ny, nz]
  /** Longitud nx*ny*nz, indexado como z*nx*ny + y*nx + x (mismo layout que FDTDGrid en Rust) */
  data: Float32Array;
}

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface RgbaColor {
  r: number;
  g: number;
  b: number;
  a: number;
}

/** Muestra el volumen en una posición NORMALIZADA [0,1]^3 con
 * interpolación trilineal -- igual que un `texture(sampler3D, uvw)` de
 * GLSL/WGSL, implementado aquí para poder probarlo sin GPU. */
export function sampleVolumeTrilinear(volume: Volume3D, uvw: Vec3): number {
  const [nx, ny, nz] = volume.dims;
  if (uvw.x < 0 || uvw.x > 1 || uvw.y < 0 || uvw.y > 1 || uvw.z < 0 || uvw.z > 1) {
    return 0;
  }
  const fx = uvw.x * (nx - 1);
  const fy = uvw.y * (ny - 1);
  const fz = uvw.z * (nz - 1);
  const x0 = Math.floor(fx), y0 = Math.floor(fy), z0 = Math.floor(fz);
  const x1 = Math.min(x0 + 1, nx - 1), y1 = Math.min(y0 + 1, ny - 1), z1 = Math.min(z0 + 1, nz - 1);
  const tx = fx - x0, ty = fy - y0, tz = fz - z0;

  const idx = (x: number, y: number, z: number) => z * nx * ny + y * nx + x;
  const v = (x: number, y: number, z: number) => volume.data[idx(x, y, z)];

  const c00 = v(x0, y0, z0) * (1 - tx) + v(x1, y0, z0) * tx;
  const c10 = v(x0, y1, z0) * (1 - tx) + v(x1, y1, z0) * tx;
  const c01 = v(x0, y0, z1) * (1 - tx) + v(x1, y0, z1) * tx;
  const c11 = v(x0, y1, z1) * (1 - tx) + v(x1, y1, z1) * tx;
  const c0 = c00 * (1 - ty) + c10 * ty;
  const c1 = c01 * (1 - ty) + c11 * ty;
  return c0 * (1 - tz) + c1 * tz;
}

/** Función de transferencia: intensidad normalizada [0,1] -> color+opacidad.
 * Colormap tipo "inferno" simplificado (negro->morado->naranja->blanco),
 * igual espíritu que el usado en las imágenes de verificación con
 * matplotlib, para que el resultado visual sea comparable. */
export function transferFunction(intensityNorm: number): RgbaColor {
  const t = Math.max(0, Math.min(1, intensityNorm));
  const r = Math.min(1, t * 2.2);
  const g = Math.min(1, Math.max(0, (t - 0.35) * 1.8));
  const b = Math.min(1, Math.max(0, (t - 0.75) * 4.0));
  const a = t; // más intensidad de campo -> más opaco (más "visible")
  return { r, g, b, a };
}

/** Un paso de raymarching: dado origen+dirección normalizados al cubo
 * unidad [0,1]^3, avanza `steps` muestras acumulando color con
 * composición "over" estándar (alpha blending front-to-back), igual
 * que haría el shader real. Se detiene antes si la opacidad satura. */
export function raymarch(
  volume: Volume3D,
  origin: Vec3,
  direction: Vec3,
  steps: number,
  maxIntensity: number,
): RgbaColor {
  let acc: RgbaColor = { r: 0, g: 0, b: 0, a: 0 };
  const stepSize = 1.0 / steps;
  for (let i = 0; i < steps; i++) {
    const t = i * stepSize;
    const p: Vec3 = {
      x: origin.x + direction.x * t,
      y: origin.y + direction.y * t,
      z: origin.z + direction.z * t,
    };
    if (p.x < 0 || p.x > 1 || p.y < 0 || p.y > 1 || p.z < 0 || p.z > 1) continue;

    const raw = sampleVolumeTrilinear(volume, p);
    const norm = maxIntensity > 0 ? raw / maxIntensity : 0;
    const c = transferFunction(norm);

    // Composición "over": acc = acc + (1-acc.a) * c
    const oneMinusA = 1 - acc.a;
    acc = {
      r: acc.r + oneMinusA * c.a * c.r,
      g: acc.g + oneMinusA * c.a * c.g,
      b: acc.b + oneMinusA * c.a * c.b,
      a: acc.a + oneMinusA * c.a,
    };
    if (acc.a > 0.98) break;
  }
  return acc;
}

/** Empaqueta un Volume3D a un ArrayBuffer con el layout exacto que
 * necesitaría un `THREE.Data3DTexture` con formato RedFormat/FloatType
 * -- la frontera real entre este algoritmo puro y el Three.js real. */
export function packForData3DTexture(volume: Volume3D): Float32Array {
  // Ya está en el layout correcto (mismo indexado); esta función existe
  // como punto único de conversión explícito, para que si el layout de
  // Data3DTexture cambia algún día, solo haya un lugar que tocar.
  return volume.data;
}
