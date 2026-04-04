use clap::{Parser, Subcommand};
use cochavira_core::api::{CochaviraEngine, EngineRequest, EngineResponse};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "bochica-cli")]
#[command(about = "CLI tools for BochicaHDL photonic simulation", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze a SystemVerilog file for semantic tokens
    Analyze {
        /// Path to the SystemVerilog file
        #[arg(short, long)]
        file: PathBuf,
    },
    /// Run a headless simulation
    Simulate {
        /// Backend to use (cpu or gpu)
        #[arg(short, long, default_value = "cpu")]
        backend: String,
        /// Number of simulation steps
        #[arg(short, long, default_value_t = 10)]
        steps: u32,
        /// Grid dimensions (x,y,z)
        #[arg(short, long, default_value = "32,32,32")]
        dims: String,
    },
    /// Check GPU availability
    GpuInfo,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze { file } => {
            let source = std::fs::read_to_string(&file)
                .map_err(|e| anyhow::anyhow!("Failed to read file: {}", e))?;
            
            let mut engine = CochaviraEngine::new_cpu();
            let response = engine.request(EngineRequest::AnalyzeSv(source));
            
            match response {
                EngineResponse::Semantic(result) => {
                    println!("Semantic analysis successful:");
                    println!("  Tokens found: {}", result.tokens.len());
                    for token in &result.tokens {
                        println!("    [{:?}] {}..{}", token.kind, token.span.0, token.span.1);
                    }
                }
                EngineResponse::Error(e) => {
                    eprintln!("Analysis failed: {}", e);
                }
                _ => {
                    eprintln!("Unexpected response type");
                }
            }
        }
        Commands::Simulate { backend, steps, dims } => {
            let dims_vec: Vec<usize> = dims
                .split(',')
                .map(|s| s.parse().expect("Invalid dimension format. Use x,y,z"))
                .collect();
            
            if dims_vec.len() != 3 {
                anyhow::bail!("Dimensions must be in format x,y,z");
            }

            let mut engine = match backend.as_str() {
                "gpu" => CochaviraEngine::new_gpu().unwrap_or_else(|_| {
                    eprintln!("GPU not available, falling back to CPU");
                    CochaviraEngine::new_cpu()
                }),
                _ => CochaviraEngine::new_cpu(),
            };

            println!("Starting simulation on {} backend...", 
                if backend == "gpu" { "GPU" } else { "CPU" });
            
            engine.request(EngineRequest::InitFDTDGrid { 
                dims: (dims_vec[0], dims_vec[1], dims_vec[2]), 
                cell_size: (1e-7, 1e-7, 1e-7)
            });
            
            engine.request(EngineRequest::RunFDTDSteps { num_steps: steps as usize });
            
            let results = engine.request(EngineRequest::GetSimulationResults);
            match results {
                EngineResponse::SimulationResults(res) => {
                    println!("Simulation completed:");
                    println!("  Timesteps: {}", res.timestep);
                    println!("  Current time: {}s", res.current_time);
                    println!("  Probes recorded: {}", res.probes.len());
                }
                _ => eprintln!("Failed to retrieve results"),
            }
        }
        Commands::GpuInfo => {
            match CochaviraEngine::new_gpu() {
                Ok(_) => println!("GPU backend is available and initialized."),
                Err(e) => println!("GPU backend not available: {:?}", e),
            }
        }
    }

    Ok(())
}
