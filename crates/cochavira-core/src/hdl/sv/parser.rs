use std::path::Path;
use std::process::{Command, Stdio};
use crate::hdl::sv::SvAst;

pub(crate) struct SvSource {
    ast: SvAst,
}

impl SvSource {
    /// Parsea usando `verible-verilog-syntax` resuelto por PATH del sistema.
    /// Para producción (binario empaquetado como sidecar de Tauri), usar
    /// `from_file_with_binary` con la ruta resuelta por el shell plugin.
    pub(crate) fn from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        Self::from_file_with_binary(path, Path::new("verible-verilog-syntax"))
    }

    pub(crate) fn from_file_with_binary(
        path: impl AsRef<Path>,
        verible_binary: impl AsRef<Path>,
    ) -> Result<Self, String> {
        let output = Command::new(verible_binary.as_ref())
            .arg("--export_json")
            .arg("--printtree")
            .arg(path.as_ref())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| format!(
                "no se pudo ejecutar {}: {e} (¿está empaquetado como sidecar o en PATH?)",
                verible_binary.as_ref().display()
            ))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Verible reportó error de sintaxis:\n{stderr}"));
        }

        let json: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|e| format!("AST de Verible corrupto: {e}"))?;

        Ok(Self { ast: SvAst::new(json) })
    }

    pub(crate) fn ast(&self) -> &SvAst {
        &self.ast
    }
}
