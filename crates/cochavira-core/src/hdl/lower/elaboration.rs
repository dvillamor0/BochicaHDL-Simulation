use crate::hdl::ir::{IrModule, IrNet, IrNode};
use crate::hdl::sv::SvAst;
use super::verible_walk::{collect_modules, RawModule};

/// Elaboration pass
///
/// Transforma el AST (JSON de Verible) en IR canónica: instancia
/// jerarquía, resuelve nombres de nets con fan-out. `top_module`, si se
/// da, fija explícitamente el módulo top; si no, se usa el único módulo
/// presente, o —si hay varios— el que ningún otro módulo instancia (regla
/// estándar para inferir el top de una jerarquía plana).
///
/// Nota de alcance: esta pasada aplana UN nivel de jerarquía (el top y
/// sus instancias directas), no recursivamente hasta las hojas. Aplanado
/// multi-nivel completo queda pendiente — ver ROADMAP.
pub(crate) fn elaborate(ast: &SvAst, top_module: Option<&str>) -> Result<IrModule, String> {
    let raw_modules = collect_modules(ast.json())?;

    let top = match top_module {
        Some(name) => raw_modules.iter().find(|m| m.name == name)
            .ok_or_else(|| format!("módulo top '{name}' no encontrado en el AST"))?,
        None => infer_top(&raw_modules)?,
    };

    let mut module = IrModule::new(top.name.clone());

    for (id, inst) in top.instances.iter().enumerate() {
        module.add_node(IrNode::from_instance(
            id,
            inst.instance_name.clone(),
            inst.module_type.clone(),
            inst.port_connections.clone(),
        ));
    }

    for net_name in &top.net_names {
        let mut net = IrNet::named(net_name.clone());
        for (id, inst) in top.instances.iter().enumerate() {
            for (port, expr) in &inst.port_connections {
                if expr == net_name || expr.starts_with(&format!("{net_name}[")) {
                    net.add_endpoint(id, port.clone());
                }
            }
        }
        module.add_net(net);
    }

    Ok(module)
}

fn infer_top(modules: &[RawModule]) -> Result<&RawModule, String> {
    if modules.len() == 1 {
        return Ok(&modules[0]);
    }
    let instantiated: std::collections::HashSet<&str> = modules.iter()
        .flat_map(|m| m.instances.iter().map(|i| i.module_type.as_str()))
        .collect();
    let candidates: Vec<&RawModule> = modules.iter()
        .filter(|m| !instantiated.contains(m.name.as_str()))
        .collect();
    match candidates.as_slice() {
        [only] => Ok(only),
        [] => Err("no se pudo inferir el módulo top: todos los módulos son instanciados por otro".to_string()),
        _ => Err(format!(
            "no se pudo inferir el módulo top de forma única (candidatos: {:?}); especifícalo explícitamente",
            candidates.iter().map(|m| &m.name).collect::<Vec<_>>()
        )),
    }
}
