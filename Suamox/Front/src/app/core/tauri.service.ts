import { Injectable } from '@angular/core';
import { invoke, Channel } from '@tauri-apps/api/core';
import type { ManufacturingProcess, PhysicalDimensions, DefectKind } from '../manufacturing/manufacturing.types';

/** Espejo de crates/cochavira-core (ver H1.3 del plan v2: comandos tipados,
 * nunca String a mano). Duplicado aquí hasta que ts-rs genere estos tipos
 * automáticamente — ver nota en manufacturing.types.ts. */
export interface InitFdtdArgs {
  dims: [number, number, number];
  cellSize: [number, number, number];
}

export interface ApplyManufacturingArgs {
  ideal: PhysicalDimensions;
  process: ManufacturingProcess;
  defects: DefectKind[];
  seed: number;
}

export interface FieldFrame {
  dims: [number, number, number];
  data: Float32Array;
  stepIndex: number;
}

/**
 * Único punto de contacto entre la UI y Tauri. Ningún componente debe
 * importar `@tauri-apps/api` directamente (ver H0.2 del plan v2) — así
 * la fricción de "cómo se llama a Tauri" se resuelve una sola vez aquí,
 * no una vez por componente / por agente que toque el código.
 */
@Injectable({ providedIn: 'root' })
export class TauriService {
  initFdtd(args: InitFdtdArgs): Promise<void> {
    return invoke<void>('init_fdtd', { args });
  }

  applyManufacturing(args: ApplyManufacturingArgs): Promise<PhysicalDimensions> {
    return invoke<PhysicalDimensions>('apply_manufacturing', { args });
  }

  /**
   * Streaming de frames de campo vía Channel binario (H3.9 del plan v2):
   * NO usar eventos normales aquí, el volumen de datos es justo el caso
   * para el que existe `Channel` — ver la nota de ancho de banda en el
   * plan sobre por qué se publica downsampled/throttled, no cada paso.
   */
  fieldFrames(onFrame: (frame: FieldFrame) => void): Promise<void> {
    const channel = new Channel<FieldFrame>();
    channel.onmessage = onFrame;
    return invoke('stream_field_frames', { onEvent: channel });
  }
}
