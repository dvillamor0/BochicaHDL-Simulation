/**
 * Espejo TypeScript de crates/cochavira-core/src/model/manufacturing/*.rs
 *
 * Estos tipos deberían, en el repo final, generarse con `ts-rs` (plan v2,
 * Fase 1) para no mantener dos definiciones a mano. Aquí se escriben a
 * mano porque este entorno de validación no puede compilar el crate real
 * (ver docs/PATCH_NOTES.md — bloqueado por versión de rustc/edition2024
 * de `wgpu`), pero los nombres y la semántica están sincronizados 1:1 con
 * el Rust real para que el `#[ts(export)]` los reemplace sin fricción.
 *
 * La función `applyProcessConstraints` de aquí SÍ es lógica real que se
 * ejecuta: da feedback instantáneo en el panel de UI mientras el usuario
 * mueve los controles, sin esperar un round-trip a Tauri. Rust sigue
 * siendo la fuente de verdad para el cálculo que de verdad alimenta la
 * malla de simulación — esta copia es deliberadamente la MISMA fórmula,
 * no una fuente de verdad alternativa.
 */

export type ManufacturingProcess =
  | 'FemtosecondLaser'
  | 'SoftLithography'
  | 'TraditionalLithography';

export interface ProcessConstraints {
  minFeatureSizeNm: number;
  sidewallAngleDeg: number;
  surfaceRoughnessRmsNm: number;
  maxAspectRatio: number;
  supportsTrue3d: boolean;
}

export const PROCESS_CONSTRAINTS: Record<ManufacturingProcess, ProcessConstraints> = {
  FemtosecondLaser: {
    minFeatureSizeNm: 800,
    sidewallAngleDeg: 75,
    surfaceRoughnessRmsNm: 40,
    maxAspectRatio: 8,
    supportsTrue3d: true,
  },
  SoftLithography: {
    minFeatureSizeNm: 500,
    sidewallAngleDeg: 85,
    surfaceRoughnessRmsNm: 5,
    maxAspectRatio: 5,
    supportsTrue3d: false,
  },
  TraditionalLithography: {
    minFeatureSizeNm: 130,
    sidewallAngleDeg: 89,
    surfaceRoughnessRmsNm: 2,
    maxAspectRatio: 10,
    supportsTrue3d: false,
  },
};

export interface LaserProcessParams {
  pulseEnergyNj: number;
  repRateKhz: number;
  scanSpeedMmS: number;
  wavelengthNm: number;
}

export interface Material {
  name: string;
  epsilonR: number;
  muR: number;
  sigma: number;
}

export const MATERIALS: Record<'Si' | 'SiO2', Material> = {
  Si: { name: 'Si', epsilonR: 12.11, muR: 1.0, sigma: 0.0 },
  SiO2: { name: 'SiO2', epsilonR: 2.10, muR: 1.0, sigma: 0.0 },
};

export interface StackParams {
  core: Material;
  substrate: Material;
  cladding?: Material;
}

export interface PhysicalDimensions {
  xSpanUm: number;
  ySpanUm: number;
  zSpanUm: number;
}

export interface ManufacturabilityReport {
  original: PhysicalDimensions;
  adjusted: PhysicalDimensions;
  clampedX: boolean;
  clampedY: boolean;
  clampedZ: boolean;
  warnings: string[];
}

export function applyProcessConstraints(
  ideal: PhysicalDimensions,
  process: ManufacturingProcess,
): ManufacturabilityReport {
  const c = PROCESS_CONSTRAINTS[process];
  const minUm = c.minFeatureSizeNm / 1000;

  const clamp = (v: number): [number, boolean] => (v < minUm ? [minUm, true] : [v, false]);

  const [x, clampedX] = clamp(ideal.xSpanUm);
  const [y, clampedY] = clamp(ideal.ySpanUm);
  const [z, clampedZ] = clamp(ideal.zSpanUm);

  const warnings: string[] = [];
  if (!c.supportsTrue3d && ideal.zSpanUm > Math.max(ideal.xSpanUm, ideal.ySpanUm) * 0.5) {
    warnings.push(
      `${process} es esencialmente planar (2.5D); esta geometría pide relieve significativo ` +
        `fuera de plano y probablemente necesite mecanizado láser en su lugar.`,
    );
  }
  const aspect = ideal.zSpanUm / Math.max(minUm, 1e-6);
  if (aspect > c.maxAspectRatio) {
    warnings.push(
      `relación de aspecto solicitada (${aspect.toFixed(1)}) excede el máximo del proceso ` +
        `(${c.maxAspectRatio.toFixed(1)})`,
    );
  }

  return {
    original: ideal,
    adjusted: { xSpanUm: x, ySpanUm: y, zSpanUm: z },
    clampedX,
    clampedY,
    clampedZ,
    warnings,
  };
}

export type DefectKind =
  | { kind: 'SidewallRoughness'; rmsNm: number; correlationLengthNm: number }
  | { kind: 'CriticalDimensionBias'; deltaNm: number }
  | { kind: 'VoidDefect'; x: number; y: number; z: number; radiusCells: number };

/** Etiqueta corta para mostrar en la lista de defectos del panel. */
export function describeDefect(d: DefectKind): string {
  switch (d.kind) {
    case 'SidewallRoughness':
      return `Rugosidad de pared: ${d.rmsNm.toFixed(1)} nm RMS (Lc=${d.correlationLengthNm} nm)`;
    case 'CriticalDimensionBias':
      return `Sesgo de dimensión crítica: ${d.deltaNm >= 0 ? '+' : ''}${d.deltaNm} nm`;
    case 'VoidDefect':
      return `Vacío puntual en (${d.x}, ${d.y}, ${d.z}), radio ${d.radiusCells} celdas`;
  }
}
