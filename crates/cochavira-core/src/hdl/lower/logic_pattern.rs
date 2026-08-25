//! Reglas de reconocimiento de patrones lógicos sobre el AST real de
//! Verible -- la mitad "de entrada" de la generación de geometría por
//! reglas: detecta `assign y = a & b;` (o `|`, `^`, `~a`) en un módulo
//! elaborado y lo traduce a un `LogicGateType` + operandos, para que el
//! binding a geometría (ver `gates.rs`) sepa qué plantilla de MZI usar.
//!
//! Basado en el AST REAL confirmado corriendo verible-verilog-syntax
//! sobre fixtures reales (compuerta_and.v, compuerta_not.v):
//!   kContinuousAssignmentStatement
//!     -> kAssignmentList -> kNetVariableAssignment
//!        -> [kLPValue (destino), "=", kExpression]
//!   kExpression -> kBinaryExpression [operando1, operador, operando2]
//!               -> kUnaryPrefixExpression [operador, operando]
//! Un identificador suelto en posición de operando aparece envuelto en
//! kFunctionCall->kReference->kLocalRoot->kUnqualifiedId->SymbolIdentifier
//! (particularidad real de la gramática de Verible, no una suposición).

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicOp {
    And,
    Or,
    Xor,
    Not,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedGate {
    pub output: String,
    pub op: LogicOp,
    /// 1 operando para Not, 2 para And/Or/Xor
    pub operands: Vec<String>,
}

/// Recorre un `kContinuousAssignmentStatement` ya localizado en el AST y,
/// si su expresión es uno de los patrones reconocidos, devuelve la
/// compuerta detectada. `None` si es una asignación que no encaja en
/// ningún patrón de la biblioteca (no es un error -- simplemente no hay
/// plantilla de geometría automática para ella).
pub fn detect_logic_gate(assign_stmt: &Value) -> Option<DetectedGate> {
    let net_assign = find_first_by_tag(assign_stmt, "kNetVariableAssignment")?;
    let children = children_of(net_assign);

    let lpvalue = children.iter().find(|c| tag_of(c) == Some("kLPValue"))?;
    let output = extract_identifier(lpvalue)?;

    let expr = children.iter().find(|c| tag_of(c) == Some("kExpression"))?;

    if let Some(bin) = find_first_by_tag(expr, "kBinaryExpression") {
        let bin_children = children_of(bin);
        if bin_children.len() != 3 {
            return None;
        }
        let op = match tag_of(bin_children[1]) {
            Some("&") => LogicOp::And,
            Some("|") => LogicOp::Or,
            Some("^") => LogicOp::Xor,
            _ => return None, // operador no reconocido por la biblioteca actual
        };
        let a = extract_identifier(bin_children[0])?;
        let b = extract_identifier(bin_children[2])?;
        return Some(DetectedGate { output, op, operands: vec![a, b] });
    }

    if let Some(unary) = find_first_by_tag(expr, "kUnaryPrefixExpression") {
        let unary_children = children_of(unary);
        if unary_children.len() != 2 {
            return None;
        }
        if tag_of(unary_children[0]) != Some("~") {
            return None;
        }
        let a = extract_identifier(unary_children[1])?;
        return Some(DetectedGate { output, op: LogicOp::Not, operands: vec![a] });
    }

    None
}

fn extract_identifier(node: &Value) -> Option<String> {
    let id = find_first_by_tag(node, "SymbolIdentifier")?;
    id.get("text").and_then(|t| t.as_str()).map(String::from)
}

// --- utilidades (mismas que verible_adapter.rs) ---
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
