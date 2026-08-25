import { ChangeDetectionStrategy, Component, computed, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { adder4Gates, evaluateAdder4, type GateNode } from './circuit.model';

/**
 * Vista integrada pedida: "la simulación digital integrado en Suamox".
 * Dos paneles alimentados por el MISMO circuito (adder4Gates, la misma
 * topología de 20 compuertas que circuit.rs::adder4 y
 * examples/full_adder_4bit.v):
 *  - Esquemático: las 20 compuertas del sumador de 4 bits, agrupadas
 *    por full-adder, con los valores lógicos actuales superpuestos.
 *  - Forma de onda: sum[3:0] y cout como pistas digitales, actualizadas
 *    al cambiar a/b/cin -- el mismo tipo de traza que produciría
 *    log_stable_transitions() en el backend real (kernel/stimulus.rs),
 *    aquí evaluado localmente para la UI en vivo.
 *
 * Límite honesto: el valor de cada compuerta se calcula con la
 * aritmética booleana ya validada (evaluateAdder4/adder4Gates), no con
 * una simulación FDTD en vivo en el navegador -- eso vendría del
 * backend real vía TauriService (ver core/tauri.service.ts), no
 * implementado aquí porque no hay Tauri real corriendo en este entorno
 * de validación. La estructura de datos y el cableado del componente sí
 * son los mismos que usaría la integración real.
 */
@Component({
  selector: 'app-circuit-viewer',
  standalone: true,
  imports: [CommonModule, FormsModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './circuit-viewer.html',
  styleUrl: './circuit-viewer.scss',
})
export class CircuitViewerComponent {
  readonly a = signal(7);
  readonly b = signal(9);
  readonly cin = signal(true);

  readonly circuit = adder4Gates();

  readonly result = computed(() => evaluateAdder4(this.a(), this.b(), this.cin()));

  readonly sumBits = computed(() => {
    const s = this.result().sum;
    return [0, 1, 2, 3].map((i) => (s & (1 << i)) !== 0);
  });

  readonly fullAdderGroups = computed(() => {
    const groups: { label: string; gates: GateNode[] }[] = [];
    for (let i = 0; i < 4; i++) {
      groups.push({
        label: `full_adder[${i}]`,
        gates: this.circuit.gates.filter((g) => g.id.startsWith(`fa${i}_`)),
      });
    }
    return groups;
  });

  setA(v: number) { this.a.set(v & 0xf); }
  setB(v: number) { this.b.set(v & 0xf); }
}
