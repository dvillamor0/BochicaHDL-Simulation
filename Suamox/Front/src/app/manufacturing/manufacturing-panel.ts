import { ChangeDetectionStrategy, Component, computed, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import {
  applyProcessConstraints,
  describeDefect,
  MATERIALS,
  PROCESS_CONSTRAINTS,
  type DefectKind,
  type ManufacturingProcess,
  type PhysicalDimensions,
} from './manufacturing.types';

/**
 * Panel de parámetros de manufactura — el equivalente fotónico a elegir
 * "footprint + fabricator constraints" en KiCad. Presentación pura: la
 * validación/ajuste se calcula aquí para feedback instantáneo, pero el
 * dato que de verdad alimenta la malla de simulación se recalcula en
 * Rust (ver H2.2 del plan v2) antes de correr FDTD.
 */
@Component({
  selector: 'app-manufacturing-panel',
  standalone: true,
  imports: [FormsModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './manufacturing-panel.html',
  styleUrl: './manufacturing-panel.scss',
})
export class ManufacturingPanelComponent {
  readonly processes: ManufacturingProcess[] = [
    'FemtosecondLaser',
    'SoftLithography',
    'TraditionalLithography',
  ];

  readonly selectedProcess = signal<ManufacturingProcess>('TraditionalLithography');
  readonly ideal = signal<PhysicalDimensions>({ xSpanUm: 20, ySpanUm: 0.5, zSpanUm: 0.22 });

  readonly coreMaterialKey = signal<'Si' | 'SiO2'>('Si');
  readonly substrateMaterialKey = signal<'Si' | 'SiO2'>('SiO2');

  readonly defects = signal<DefectKind[]>([]);

  readonly constraints = computed(() => PROCESS_CONSTRAINTS[this.selectedProcess()]);
  readonly report = computed(() => applyProcessConstraints(this.ideal(), this.selectedProcess()));
  readonly core = computed(() => MATERIALS[this.coreMaterialKey()]);
  readonly substrate = computed(() => MATERIALS[this.substrateMaterialKey()]);

  readonly defectDescriptions = computed(() => this.defects().map(describeDefect));

  updateSpan(axis: 'xSpanUm' | 'ySpanUm' | 'zSpanUm', value: number) {
    this.ideal.update((d) => ({ ...d, [axis]: value }));
  }

  addVoidDefect() {
    this.defects.update((ds) => [
      ...ds,
      { kind: 'VoidDefect', x: 10, y: 4, z: 4, radiusCells: 2 },
    ]);
  }

  addSidewallRoughness() {
    this.defects.update((ds) => [
      ...ds,
      { kind: 'SidewallRoughness', rmsNm: this.constraints().surfaceRoughnessRmsNm, correlationLengthNm: 60 },
    ]);
  }

  removeDefect(index: number) {
    this.defects.update((ds) => ds.filter((_, i) => i !== index));
  }
}
