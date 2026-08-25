import { describe, it, expect, beforeEach } from 'vitest';
import { TestBed } from '@angular/core/testing';
import { CircuitViewerComponent } from './circuit-viewer';

/**
 * Verificación real de que el diagrama 2D digital se RENDERIZA, no solo
 * que la lógica de datos da los números correctos (eso ya está probado
 * en circuit.model.spec.ts). Monta el componente de verdad con
 * TestBed + jsdom, y lee el DOM resultante.
 */
describe('CircuitViewerComponent (DOM real, no solo lógica)', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({
      imports: [CircuitViewerComponent],
    });
  });

  it('renderiza 5 filas de forma de onda (sum[0..3] + cout) con sus valores', () => {
    const fixture = TestBed.createComponent(CircuitViewerComponent);
    fixture.detectChanges();
    const el: HTMLElement = fixture.nativeElement;

    const waveRows = el.querySelectorAll('.wave-row');
    expect(waveRows.length).toBe(5); // sum[0], sum[1], sum[2], sum[3], cout

    const labels = Array.from(waveRows).map((r) => r.querySelector('.wave-label')?.textContent?.trim());
    expect(labels).toEqual(['sum[0]', 'sum[1]', 'sum[2]', 'sum[3]', 'cout']);
  });

  it('con a=7, b=9, cin=true, el DOM muestra sum=0001 y cout=1 (7+9+1=17, desborda)', () => {
    const fixture = TestBed.createComponent(CircuitViewerComponent);
    const component = fixture.componentInstance;
    component.setA(7);
    component.setB(9);
    component.cin.set(true);
    fixture.detectChanges();

    const el: HTMLElement = fixture.nativeElement;
    const bits = Array.from(el.querySelectorAll('.wave-bit')).map((b) => b.textContent?.trim());
    // sum[0..3] = 1,0,0,0 (valor 1) + cout=1
    expect(bits).toEqual(['1', '0', '0', '0', '1']);

    const highBits = el.querySelectorAll('.wave-bit.high');
    expect(highBits.length).toBe(2); // sum[0]=1 y cout=1 son los únicos "high"

    const resultText = el.querySelector('.result')?.textContent ?? '';
    expect(resultText).toContain('7 + 9 + 1 = 1');
    expect(el.querySelector('.overflow')).not.toBeNull();
  });

  it('renderiza el esquemático completo: 4 bloques full-adder, 20 compuertas en el DOM', () => {
    const fixture = TestBed.createComponent(CircuitViewerComponent);
    fixture.detectChanges();
    const el: HTMLElement = fixture.nativeElement;

    const faBlocks = el.querySelectorAll('.fa-block');
    expect(faBlocks.length).toBe(4);

    const gateNodes = el.querySelectorAll('.gate');
    expect(gateNodes.length).toBe(20); // 4 full adders x 5 compuertas cada uno

    // La primera compuerta del primer full-adder debe ser el XOR de a0,b0
    const firstGateText = gateNodes[0].textContent ?? '';
    expect(firstGateText).toContain('Xor');
    expect(firstGateText).toContain('a0');
    expect(firstGateText).toContain('b0');
  });

  it('cambiar la entrada a en vivo actualiza el DOM (no queda un valor viejo)', () => {
    const fixture = TestBed.createComponent(CircuitViewerComponent);
    const component = fixture.componentInstance;
    component.setA(0);
    component.setB(0);
    component.cin.set(false);
    fixture.detectChanges();

    let resultText = fixture.nativeElement.querySelector('.result')?.textContent ?? '';
    expect(resultText).toContain('0 + 0 + 0 = 0');

    component.setA(15);
    component.setB(15);
    component.cin.set(true);
    fixture.detectChanges();

    resultText = fixture.nativeElement.querySelector('.result')?.textContent ?? '';
    // 15+15+1=31 -> sum(4bit)=15, cout=1
    expect(resultText).toContain('15 + 15 + 1 = 15');
    expect(fixture.nativeElement.querySelector('.overflow')).not.toBeNull();
  });
});
