//! Parser de testbench sobre AST real de Verible -- Paso 2 del pedido
//! ("las instrucciones de tiempo del testbench (#10) se traducen en una
//! línea de tiempo física continua"). Basado en el AST real confirmado
//! sobre `tb_and.v`:
//!   kInitialStatement -> kSeqBlock -> kBlockItemStatementList -> [stmt*]
//! donde cada stmt es:
//!   kNetVariableAssignment                (asignación inmediata, t no avanza)
//!   kProceduralTimingControlStatement      (== kDelay + kNetVariableAssignment)
//!     kDelay -> ["#", kDelayValue -> TK_DecNumber]

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct StimulusEvent {
    /// Tiempo de simulación acumulado (unidades del testbench, p. ej. ns)
    /// en el que ocurre el cambio -- NO tiempo físico de FDTD todavía;
    /// eso se resuelve al escalar por el factor tiempo-testbench ->
    /// tiempo-FDTD en el controlador (ver stimulus.rs).
    pub time: u64,
    pub signal: String,
    pub value: u8, // 0 o 1 (valores multivaluados/X de entrada no soportados aún)
}

/// Recorre un `kInitialStatement` ya localizado y devuelve la lista
/// ordenada de eventos de estímulo (tiempo acumulado, señal, valor).
pub fn parse_initial_block(initial_stmt: &Value) -> Vec<StimulusEvent> {
    let mut events = Vec::new();
    let mut t: u64 = 0;

    let Some(stmt_list) = find_first_by_tag(initial_stmt, "kBlockItemStatementList") else {
        return events;
    };

    for stmt in children_of(stmt_list) {
        match tag_of(stmt) {
            Some("kNetVariableAssignment") => {
                if let Some(ev) = extract_assignment(stmt, t) {
                    events.push(ev);
                }
            }
            Some("kProceduralTimingControlStatement") => {
                let stmt_children = children_of(stmt);
                let Some(delay_node) = stmt_children.iter().find(|c| tag_of(c) == Some("kDelay")) else { continue };
                let Some(delay_val) = extract_delay_value(delay_node) else { continue };
                t += delay_val;

                let Some(assign) = stmt_children.iter().find(|c| tag_of(c) == Some("kNetVariableAssignment")) else { continue };
                if let Some(ev) = extract_assignment(assign, t) {
                    events.push(ev);
                }
            }
            _ => {}
        }
    }

    events
}

fn extract_delay_value(delay_node: &Value) -> Option<u64> {
    let delay_val_node = find_first_by_tag(delay_node, "kDelayValue")?;
    let num = find_first_by_tag(delay_val_node, "TK_DecNumber")?;
    num.get("text").and_then(|t| t.as_str())?.parse().ok()
}

fn extract_assignment(assign: &Value, time: u64) -> Option<StimulusEvent> {
    let children = children_of(assign);
    let lpvalue = children.iter().find(|c| tag_of(c) == Some("kLPValue"))?;
    let signal = find_first_by_tag(lpvalue, "SymbolIdentifier")?
        .get("text").and_then(|t| t.as_str())?.to_string();

    let expr = children.iter().find(|c| tag_of(c) == Some("kExpression"))?;
    let num = find_first_by_tag(expr, "TK_DecNumber")?;
    let value: u8 = num.get("text").and_then(|t| t.as_str())?.parse().ok()?;

    Some(StimulusEvent { time, signal, value })
}

// --- utilidades (mismas que verible_adapter.rs/logic_pattern.rs) ---
fn tag_of(node: &Value) -> Option<&str> { node.get("tag").and_then(|t| t.as_str()) }
fn children_of(node: &Value) -> Vec<&Value> {
    node.get("children").and_then(|c| c.as_array())
        .map(|arr| arr.iter().filter(|v| !v.is_null()).collect()).unwrap_or_default()
}
fn find_first_by_tag<'a>(node: &'a Value, tag: &str) -> Option<&'a Value> {
    if tag_of(node) == Some(tag) { return Some(node); }
    for child in children_of(node) {
        if let Some(found) = find_first_by_tag(child, tag) { return Some(found); }
    }
    None
}
