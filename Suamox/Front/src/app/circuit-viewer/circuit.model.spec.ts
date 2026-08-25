import { describe, it, expect } from 'vitest';
import { adder4Gates, evaluateAdder4, fullAdderGates } from './circuit.model';

describe('fullAdderGates', () => {
  it('produce exactamente 5 compuertas (2 XOR, 2 AND, 1 OR)', () => {
    const { gates } = fullAdderGates(0, 'cin');
    expect(gates.length).toBe(5);
    expect(gates.filter((g) => g.op === 'Xor').length).toBe(2);
    expect(gates.filter((g) => g.op === 'And').length).toBe(2);
    expect(gates.filter((g) => g.op === 'Or').length).toBe(1);
  });
});

describe('adder4Gates', () => {
  it('encadena 4 full adders por la señal de acarreo', () => {
    const { gates, sumSignals, coutSignal } = adder4Gates();
    expect(gates.length).toBe(20); // 4 full adders x 5 compuertas
    expect(sumSignals.length).toBe(4);
    expect(coutSignal).toBe('fa3_cout');
  });
});

describe('evaluateAdder4', () => {
  it('coincide con la aritmética real en las 512 combinaciones', () => {
    for (let a = 0; a < 16; a++) {
      for (let b = 0; b < 16; b++) {
        for (const cin of [false, true]) {
          const { sum, cout } = evaluateAdder4(a, b, cin);
          const expected = a + b + (cin ? 1 : 0);
          expect(sum).toBe(expected & 0xf);
          expect(cout).toBe(expected > 0xf);
        }
      }
    }
  });

  it('7 + 9 + acarreo = 17, desborda a suma=1 con cout=true', () => {
    const { sum, cout } = evaluateAdder4(7, 9, true);
    expect(sum).toBe(1);
    expect(cout).toBe(true);
  });
});
