import { describe, it, expect } from 'vitest';
import {
  applyProcessConstraints,
  describeDefect,
  PROCESS_CONSTRAINTS,
  type DefectKind,
} from './manufacturing.types';

describe('applyProcessConstraints', () => {
  it('recorta al mínimo fabricable cuando el diseño pide menos que el proceso', () => {
    const report = applyProcessConstraints(
      { xSpanUm: 5, ySpanUm: 0.08, zSpanUm: 0.08 },
      'TraditionalLithography',
    );
    expect(report.clampedY).toBe(true);
    expect(report.clampedZ).toBe(true);
    expect(report.adjusted.ySpanUm).toBeCloseTo(0.13, 6);
  });

  it('no recorta cuando el diseño ya es fabricable', () => {
    const report = applyProcessConstraints(
      { xSpanUm: 5, ySpanUm: 0.5, zSpanUm: 0.22 },
      'TraditionalLithography',
    );
    expect(report.clampedX).toBe(false);
    expect(report.clampedY).toBe(false);
    expect(report.clampedZ).toBe(false);
  });

  it('avisa de relieve 3D fuerte en procesos planares, pero no en láser de femtosegundo', () => {
    const ideal = { xSpanUm: 5, ySpanUm: 0.3, zSpanUm: 3.0 };
    const lito = applyProcessConstraints(ideal, 'TraditionalLithography');
    const laser = applyProcessConstraints(ideal, 'FemtosecondLaser');

    expect(lito.warnings.some((w) => w.includes('esencialmente planar'))).toBe(true);
    expect(laser.warnings.some((w) => w.includes('esencialmente planar'))).toBe(false);
  });

  it('los tres procesos tienen restricciones estrictamente ordenadas por resolución', () => {
    // Traditional < SoftLitho < FemtosecondLaser en tamaño mínimo de feature
    expect(PROCESS_CONSTRAINTS.TraditionalLithography.minFeatureSizeNm)
      .toBeLessThan(PROCESS_CONSTRAINTS.SoftLithography.minFeatureSizeNm);
    expect(PROCESS_CONSTRAINTS.SoftLithography.minFeatureSizeNm)
      .toBeLessThan(PROCESS_CONSTRAINTS.FemtosecondLaser.minFeatureSizeNm);
  });
});

describe('describeDefect', () => {
  it('describe cada variante de defecto de forma legible', () => {
    const roughness: DefectKind = { kind: 'SidewallRoughness', rmsNm: 15, correlationLengthNm: 60 };
    const bias: DefectKind = { kind: 'CriticalDimensionBias', deltaNm: -20 };
    const void_: DefectKind = { kind: 'VoidDefect', x: 20, y: 4, z: 4, radiusCells: 2 };

    expect(describeDefect(roughness)).toContain('15.0 nm RMS');
    expect(describeDefect(bias)).toContain('-20 nm');
    expect(describeDefect(void_)).toContain('(20, 4, 4)');
  });
});
