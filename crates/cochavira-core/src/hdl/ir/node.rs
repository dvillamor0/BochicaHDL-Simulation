/// Instancia de módulo dentro de la IR (jerarquía de diseño).
///
/// Antes de este cambio, `IrNode` solo tenía un `id: usize` sin nombre,
/// tipo ni conexiones — insuficiente para construir un netlist real. Se
/// amplía con lo mínimo que la elaboración necesita para producir algo
/// consumible por `model::physics::mapping::BindingRegistry`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct IrNode {
    id: usize,
    instance_name: String,
    /// Nombre del módulo tipo (p. ej. "full_adder"); vacío para nodos
    /// primitivos que no vienen de una instanciación de módulo.
    module_type: String,
    /// (nombre_de_puerto, expresión_conectada_como_texto)
    port_connections: Vec<(String, String)>,
}

impl IrNode {
    pub(crate) fn new(id: usize) -> Self {
        Self { id, instance_name: String::new(), module_type: String::new(), port_connections: Vec::new() }
    }

    pub(crate) fn from_instance(
        id: usize,
        instance_name: impl Into<String>,
        module_type: impl Into<String>,
        port_connections: Vec<(String, String)>,
    ) -> Self {
        Self { id, instance_name: instance_name.into(), module_type: module_type.into(), port_connections }
    }

    pub(crate) fn id(&self) -> usize { self.id }
    pub(crate) fn instance_name(&self) -> &str { &self.instance_name }
    pub(crate) fn module_type(&self) -> &str { &self.module_type }
    pub(crate) fn port_connections(&self) -> &[(String, String)] { &self.port_connections }
}
