/// Conexión con nombre entre nodos de la IR.
///
/// Se amplía de un simple par `(from, to)` de índices a un nombre de red
/// (necesario para trazabilidad y depuración: "c1", "sum[2]", etc.) más
/// una lista de extremos, porque una red SystemVerilog real puede tener
/// más de dos puntos conectados (fan-out), no solo dos.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct IrNet {
    name: String,
    /// (id_del_nodo, nombre_del_puerto_en_ese_nodo)
    endpoints: Vec<(usize, String)>,
}

impl IrNet {
    pub(crate) fn new(from: usize, to: usize) -> Self {
        Self { name: String::new(), endpoints: vec![(from, String::new()), (to, String::new())] }
    }

    pub(crate) fn named(name: impl Into<String>) -> Self {
        Self { name: name.into(), endpoints: Vec::new() }
    }

    pub(crate) fn add_endpoint(&mut self, node_id: usize, port: impl Into<String>) {
        self.endpoints.push((node_id, port.into()));
    }

    pub(crate) fn name(&self) -> &str { &self.name }
    pub(crate) fn endpoints(&self) -> &[(usize, String)] { &self.endpoints }
}
