/**
 * Modelo de datos del visor de circuito -- espejo TS de lo que produce
 * la prueba de aceptación real (crates/cochavira-core, circuit.rs +
 * kernel/stimulus.rs LoggedTransition). Framework-agnóstico a propósito
 * para poder testear la lógica sin TestBed/DOM (ver manufacturing.types.ts
 * de la ronda anterior, mismo patrón).
 */

export type LogicLevel = 'Zero' | 'One' | 'X';

export interface LoggedTransition {
  stepOrTime: number;
  signal: string;
  level: LogicLevel;
}

export interface GateNode {
  id: string;
  op: 'And' | 'Or' | 'Xor' | 'Not';
  inputs: string[];
  output: string;
}

/** Full adder de 1 bit: 5 compuertas (2 XOR, 2 AND, 1 OR), misma
 * topología que circuit.rs::full_adder y examples/full_adder_4bit.v. */
export function fullAdderGates(bitIndex: number, cinSignal: string): { gates: GateNode[]; coutSignal: string; sumSignal: string } {
  const p = `fa${bitIndex}`;
  const ab = `${p}_ab`;
  const sum = `${p}_sum`;
  const g1 = `${p}_g1`;
  const g2 = `${p}_g2`;
  const cout = `${p}_cout`;
  const gates: GateNode[] = [
    { id: `${p}_xor1`, op: 'Xor', inputs: [`a${bitIndex}`, `b${bitIndex}`], output: ab },
    { id: `${p}_xor2`, op: 'Xor', inputs: [ab, cinSignal], output: sum },
    { id: `${p}_and1`, op: 'And', inputs: [`a${bitIndex}`, `b${bitIndex}`], output: g1 },
    { id: `${p}_and2`, op: 'And', inputs: [cinSignal, ab], output: g2 },
    { id: `${p}_or`, op: 'Or', inputs: [g1, g2], output: cout },
  ];
  return { gates, coutSignal: cout, sumSignal: sum };
}

/** Sumador de 4 bits completo -- 4 full adders encadenados por acarreo,
 * igual que adder4() en circuit.rs y el módulo `adder4` de
 * examples/full_adder_4bit.v (la IP digital usada desde la primera
 * ronda de esta sesión). */
export function adder4Gates(): { gates: GateNode[]; sumSignals: string[]; coutSignal: string } {
  let carry = 'cin';
  const allGates: GateNode[] = [];
  const sums: string[] = [];
  for (let i = 0; i < 4; i++) {
    const { gates, coutSignal, sumSignal } = fullAdderGates(i, carry);
    allGates.push(...gates);
    sums.push(sumSignal);
    carry = coutSignal;
  }
  return { gates: allGates, sumSignals: sums, coutSignal: carry };
}

/** Evalúa el circuito completo para una entrada concreta -- misma
 * aritmética que circuit.rs::adder4_matches_arithmetic, usada aquí para
 * poder mostrar valores en vivo en el esquemático sin tener que llamar
 * al backend por cada cambio de UI. */
export function evaluateAdder4(a: number, b: number, cin: boolean): { sum: number; cout: boolean } {
  const total = a + b + (cin ? 1 : 0);
  return { sum: total & 0xf, cout: total > 0xf };
}
