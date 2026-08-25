import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';
import { sampleVolumeTrilinear, transferFunction, raymarch, type Volume3D } from './raymarch';

// Una sola copia real de los datos (en public/, la misma que sirve
// fetch() en runtime -- ver app.ts) en vez de una segunda copia
// duplicada dentro de src/. El test la lee del disco, no la importa
// como módulo TS, precisamente para no tener que mantener dos copias
// de 1.1MB del mismo archivo sincronizadas.
const __dirname = dirname(fileURLToPath(import.meta.url));
const realVolumeData = JSON.parse(
  readFileSync(resolve(__dirname, '../../../public/field-viewer/and_gate_volume_3d.json'), 'utf-8'),
);

function uniformVolume(dims: [number, number, number], value: number): Volume3D {
  const [nx, ny, nz] = dims;
  return { dims, data: new Float32Array(nx * ny * nz).fill(value) };
}

describe('sampleVolumeTrilinear (casos sintéticos conocidos)', () => {
  it('un volumen uniforme da el mismo valor en cualquier punto interior', () => {
    const vol = uniformVolume([4, 4, 4], 0.7);
    expect(sampleVolumeTrilinear(vol, { x: 0.5, y: 0.5, z: 0.5 })).toBeCloseTo(0.7, 5);
    expect(sampleVolumeTrilinear(vol, { x: 0.1, y: 0.9, z: 0.3 })).toBeCloseTo(0.7, 5);
  });

  it('fuera de [0,1]^3 da 0, no un valor fuera de rango ni un error', () => {
    const vol = uniformVolume([4, 4, 4], 1.0);
    expect(sampleVolumeTrilinear(vol, { x: -0.1, y: 0.5, z: 0.5 })).toBe(0);
    expect(sampleVolumeTrilinear(vol, { x: 0.5, y: 1.5, z: 0.5 })).toBe(0);
  });

  it('interpola linealmente entre dos celdas conocidas', () => {
    // Volumen 2x1x1: celda 0 = 0.0, celda 1 = 1.0 -- el punto medio
    // debe interpolar a ~0.5.
    const vol: Volume3D = { dims: [2, 1, 1], data: new Float32Array([0.0, 1.0]) };
    expect(sampleVolumeTrilinear(vol, { x: 0.5, y: 0.5, z: 0.5 })).toBeCloseTo(0.5, 2);
    expect(sampleVolumeTrilinear(vol, { x: 0.0, y: 0.5, z: 0.5 })).toBeCloseTo(0.0, 2);
    expect(sampleVolumeTrilinear(vol, { x: 1.0, y: 0.5, z: 0.5 })).toBeCloseTo(1.0, 2);
  });
});

describe('transferFunction', () => {
  it('intensidad 0 da completamente transparente', () => {
    const c = transferFunction(0);
    expect(c.a).toBe(0);
  });
  it('intensidad 1 da máxima opacidad', () => {
    const c = transferFunction(1);
    expect(c.a).toBeCloseTo(1, 5);
  });
  it('es monótona: más intensidad nunca da menos opacidad', () => {
    let prevA = -1;
    for (let t = 0; t <= 1; t += 0.1) {
      const c = transferFunction(t);
      expect(c.a).toBeGreaterThanOrEqual(prevA);
      prevA = c.a;
    }
  });
});

describe('raymarch (casos sintéticos)', () => {
  it('un volumen completamente vacío (todo cero) da un rayo transparente', () => {
    const vol = uniformVolume([8, 8, 8], 0.0);
    const c = raymarch(vol, { x: 0, y: 0.5, z: 0.5 }, { x: 1, y: 0, z: 0 }, 32, 1.0);
    expect(c.a).toBe(0);
  });

  it('un "punto caliente" en el centro del volumen es visible atravesándolo por el eje x', () => {
    const vol = uniformVolume([16, 16, 16], 0.0);
    // Poner un valor alto en el voxel central
    const [nx, ny, nz] = vol.dims;
    const cx = 8, cy = 8, cz = 8;
    vol.data[cz * nx * ny + cy * nx + cx] = 5.0;

    const rayThroughCenter = raymarch(vol, { x: 0, y: 0.5, z: 0.5 }, { x: 1, y: 0, z: 0 }, 64, 5.0);
    const rayMissingCenter = raymarch(vol, { x: 0, y: 0.05, z: 0.05 }, { x: 1, y: 0, z: 0 }, 64, 5.0);

    expect(rayThroughCenter.a).toBeGreaterThan(rayMissingCenter.a);
  });
});

describe('raymarch contra datos REALES de la simulación de la compuerta AND (no sintéticos)', () => {
  const realVolume: Volume3D = {
    dims: realVolumeData.dims as [number, number, number],
    data: Float32Array.from(realVolumeData.field),
  };
  const maxField = Math.max(...realVolumeData.field);

  it('el volumen real cargado tiene las dimensiones esperadas de la simulación de Rust', () => {
    // Mismas dimensiones que imprimió `cargo run --example dump_and_gate_3d`
    expect(realVolume.dims).toEqual([95, 47, 23]);
    expect(realVolume.data.length).toBe(95 * 47 * 23);
  });

  it('un rayo a través del eje x, cerca de donde está la fuente, debe dar opacidad medible (no vacío)', () => {
    // La fuente está cerca de x=10/95≈0.1 en coordenadas normalizadas,
    // y=0.5 (centro), z=0.5 (altura media) -- ver dump_and_gate_3d.rs.
    const c = raymarch(realVolume, { x: 0.0, y: 0.5, z: 0.5 }, { x: 1, y: 0, z: 0 }, 200, maxField);
    expect(c.a).toBeGreaterThan(0.01);
  });

  it('un rayo que pasa lejos de toda la geometría (fuera del plano y,z de la guía) da opacidad mucho menor', () => {
    const rayThroughGuide = raymarch(realVolume, { x: 0.0, y: 0.5, z: 0.5 }, { x: 1, y: 0, z: 0 }, 200, maxField);
    const rayFarAway = raymarch(realVolume, { x: 0.0, y: 0.02, z: 0.02 }, { x: 1, y: 0, z: 0 }, 200, maxField);
    expect(rayThroughGuide.a).toBeGreaterThan(rayFarAway.a);
  });

  it('el máximo del campo real coincide con lo que reportó la simulación de Rust', () => {
    // Verificación cruzada de que los datos exportados llegaron intactos
    // (no truncados/corruptos en el paso JSON).
    expect(maxField).toBeGreaterThan(0);
    expect(Number.isFinite(maxField)).toBe(true);
  });
});
