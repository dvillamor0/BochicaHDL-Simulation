import { AfterViewInit, Component, ElementRef, ViewChild, signal } from '@angular/core';
import { ManufacturingPanelComponent } from './manufacturing/manufacturing-panel';
import { CircuitViewerComponent } from './circuit-viewer/circuit-viewer';
import { FieldViewerComponent } from './field-viewer/field-viewer';
import type { Volume3D } from './field-viewer/raymarch';

@Component({
  selector: 'app-root',
  imports: [ManufacturingPanelComponent, CircuitViewerComponent, FieldViewerComponent],
  templateUrl: './app.html',
  styleUrl: './app.scss',
})
export class App implements AfterViewInit {
  protected readonly title = signal('BochicaHDL — validación de extremo a extremo');
  @ViewChild(FieldViewerComponent) fieldViewer?: FieldViewerComponent;

  async ngAfterViewInit(): Promise<void> {
    // Carga el volumen 3D REAL de la simulación de la compuerta AND
    // (generado por crates/cochavira-core, examples/dump_and_gate_3d.rs
    // -- ver docs/PATCH_NOTES). En producción esto llegaría por
    // TauriService/Channel (H3.9 del plan v2), no por fetch de un JSON
    // estático -- aquí se usa el JSON estático porque no hay un backend
    // Tauri real corriendo en este entorno de validación.
    try {
      const res = await fetch('field-viewer/and_gate_volume_3d.json');
      const raw = await res.json();
      const volume: Volume3D = {
        dims: raw.dims,
        data: Float32Array.from(raw.field),
      };
      this.fieldViewer?.loadVolume(volume);
    } catch {
      // Sin servidor real detrás (ej. en tests unitarios sin dev
      // server), o sin backend Tauri todavía conectado en producción --
      // degradar con gracia, no romper el resto de la app.
    }
  }
}
