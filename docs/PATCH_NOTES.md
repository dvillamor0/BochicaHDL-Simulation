# Notas del parche — referenciadas desde el código, resumen central

Este archivo es el punto central al que apuntan los comentarios
"ver docs/PATCH_NOTES" repartidos por el código añadido en esta serie
de sesiones. Resume, por área, qué se hizo, qué se validó de verdad, y
qué queda pendiente de verificar en una máquina con las herramientas
que este entorno de desarrollo no tenía (GPU, navegador, `rustc`
actualizado).

## Entorno en el que se escribió este parche
- Sin GPU (`/dev/dri` inexistente, sin Vulkan).
- Sin navegador/Chromium (sin renderizado WebGL real posible).
- `rustc` 1.75 vía apt — el workspace real necesita ≥1.85 (edition 2024,
  `wgpu` 29). Todo el Rust nuevo se validó en un crate aislado
  (`bochica_sandbox_validation`, edition 2021, sin `wgpu`) antes de
  portarlo a los paths reales del repo.

## Motor físico (crates/cochavira-core)
- **4 bugs numéricos reales encontrados y corregidos** en el motor
  heredado: asimetría direccional y falta de división por Δ en
  `fdtd_cpu.rs`; fórmula de Möller-Trumbore con `cross(s,edge2)` en vez
  de `cross(s,edge1)` en `geometry/stl.rs`; epsilon absoluto (no
  relativo a escala) en la misma intersección rayo-triángulo, que hacía
  fallar la voxelización a escala real (metros SI); fórmula de pérdida
  eléctrica `1-loss` (debía ser `(1-loss)/(1+loss)`, inestable con el
  sigma grande que necesita un PML real.
- PML matched-loss (no CPML completo): ~276dB de reducción de reflexión
  en incidencia casi-normal (guías rectas), ~1% en radiación
  omnidireccional -- limitación conocida y documentada, no oculta.
- Material Kerr (`model/physics/kerr.rs`): mecanismo validado (signo
  correcto, responde al campo), pero la magnitud NO coincide
  cuantitativamente con la fórmula de bulk para un modo confinado
  (posible factor de confinamiento modal + limitaciones del esquema
  explícito/lagged + extracción de fase por cruce de cero) -- reportado
  con el número real, no maquillado.
- Geometría arbitraria (STL + procedural: anillos, guías por camino,
  MZI) + caché de geometría + biblioteca de compuertas lógicas
  (AND/NOT reales sobre topología de interruptor MZI; OR/XOR compuestos
  vía identidades booleanas sobre AND/NOT, no plantillas ópticas nuevas
  sin probar).
- **Bug de lógica real encontrado y corregido**: la compuerta NOT en
  `gates.rs` calculaba un BUFFER (salida=entrada), no una negación --
  el mapeo de sesgo de fase estaba invertido.
- **Limitación de diseño real, documentada, no resuelta**: las
  compuertas AND/NOT/OR/XOR son "cuasi-estáticas" (el sesgo de control
  se hornea en la geometría generada, no responde en tiempo real a una
  señal óptica de control cambiante). Un interruptor dinámico real
  necesitaría el brazo de control como segmento Kerr modulado por la
  potencia óptica inyectada en cada paso -- no implementado.
- Pipeline de testbench→estímulo→FDTD→umbral de potencia→transición
  lógica (`kernel/stimulus.rs`, `hdl/lower/testbench.rs`): validado de
  extremo a extremo con el motor FDTD real (no solo componentes
  aislados), incluida la corrección de "potencia acumulada" (media
  móvil sobre un período óptico, no muestra instantánea).
- Backend GPU (`backend/gpu/{buffers,pipelines,backend}.rs`): TODO
  cerrado, con shaders WGSL en `vec4<f32>` nativo (dos variantes: una
  de referencia simple, otra optimizada con memoria compartida por
  workgroup). El ALGORITMO de tiling se validó bit a bit contra el
  motor de referencia mediante una emulación en CPU
  (`kernel/gpu_tiling_emulation.rs`, 3 escenarios, diferencia exacta
  0.0). La traducción Rust→API de `wgpu` se verificó puntualmente contra
  documentación real (se encontró y corrigió `Maintain`→`PollType`,
  que habría roto la compilación) pero NUNCA se compiló/ejecutó con GPU
  real -- primer paso recomendado: `cargo check -p cochavira_core` en
  una máquina con toolchain actualizado.

## Frontend (Suamox/Front)
- Migrado de JS vanilla (conservado en `Front-legacy-vanilla/`) a
  Angular 20 zoneless + signals, con Vitest (jsdom) para tests reales
  de DOM, no solo de lógica.
- Panel de manufactura, visor de circuito (esquemático + forma de onda
  digital de un sumador de 4 bits, 20 compuertas, misma topología que
  `examples/full_adder_4bit.v`), y visor 3D de campos (raymarching
  sobre `Data3DTexture`).
- El algoritmo de raymarching se implementó primero en TypeScript puro
  (`field-viewer/raymarch.ts`), sin dependencia de WebGL, y se probó
  contra datos SINTÉTICOS conocidos Y datos REALES de una simulación
  FDTD completa de la compuerta AND (volumen 3D real, 95×47×23 celdas,
  exportado desde Rust) -- misma disciplina que la emulación de tiling
  del backend GPU: validar el álgebra donde se puede ejecutar, antes de
  traducir a la tecnología de render que no se puede probar aquí.
- El fragment shader GLSL del visor 3D es traducción directa del
  TypeScript ya validado -- no se pudo ejecutar en un WebGL real (sin
  navegador/GPU en este entorno). Se verificó que compila (`tsc
  --noEmit` limpio contra los tipos reales de `three`) y que la app
  degrada con gracia si WebGL no está disponible (encontrado real vía
  el propio test: `THREE.WebGLRenderer` lanza en jsdom sin WebGL,
  capturado con try/catch en vez de romper la app).
- **Lo que NO se verificó**: cómo se ve de verdad el renderizado WebGL
  en un navegador real. Las imágenes generadas con matplotlib durante
  el desarrollo (para inspeccionar los datos crudos de la simulación)
  NO son el componente Three.js/Suamox real -- se usaron solo para
  depurar la física, no como sustituto de la verificación visual real,
  que queda pendiente para una máquina con navegador.

## Composición de circuitos (AND → sumador de 4 bits)
- Primitiva AND validada con **campos FDTD reales** (no solo lógica):
  geometría completa (entrada+splitter+2 brazos) estampada en un grid
  compartido, señal inyectada en el puerto de entrada real, salida
  medida por superposición numérica de ambos brazos (no un solo brazo
  aislado -- error metodológico real encontrado y corregido en esta
  misma ronda). Contraste medido AND(1,1) vs AND(0,1): ~1.64x, con el
  signo físico correcto pero modesto -- la inspección visual de los
  datos reales (no matplotlib como sustituto de Suamox, sino como
  depuración del motor) mostró que la fuente puntual acopla débilmente
  al modo guiado (caída de 3-4 órdenes de magnitud fuente→brazo),
  matizando la confianza en la magnitud exacta del contraste medido.
- OR, XOR, full adder, sumador de 4 bits: validados a nivel de
  **composición lógica** (512 combinaciones de a,b,cin verificadas
  contra la aritmética real), NO como una única simulación FDTD
  continua de las ~88 compuertas que necesitaría un sumador de 4 bits
  completo -- computacionalmente intratable en este entorno sin GPU.
  Documentado como decisión de alcance explícita, no una omisión oculta.

## Próximos pasos recomendados, en orden
1. `cargo check -p cochavira_core` con un toolchain actualizado --
   primer punto real de fallo si queda API de `wgpu` sin verificar.
2. `npm run build --prefix Suamox/Front` + `cargo tauri dev` en una
   máquina con navegador real -- primera verificación visual genuina
   del visor 3D.
3. Validar en GPU real la variante optimizada de los shaders (memoria
   compartida) contra la de referencia, mismo criterio que ya usa el
   proyecto para CPU vs GPU.
4. Diseñar el mecanismo de control dinámico real de las compuertas
   (brazo Kerr modulado por señal óptica en vivo) para reemplazar el
   modelo cuasi-estático actual.
5. Si se necesita validar físicamente el sumador de 4 bits completo (no
   solo su composición lógica), evaluar un slice a escala reducida
   (menos compuertas, guías más cortas) como paso intermedio tratable.
