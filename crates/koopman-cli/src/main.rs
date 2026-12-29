use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use koopman_core::koopman_edmd::run_koopman_vs_linear_benchmark;
use koopman_core::mean_field_games::solve_lasry_lions_mfg;

fn run_verification(out_dir: PathBuf) -> Result<(), String> {
    let t0 = Instant::now();
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let kp = run_koopman_vs_linear_benchmark();
    let mfg = solve_lasry_lions_mfg();
    let ms = t0.elapsed().as_secs_f64() * 1000.0;

    let report = format!(
        "{{\n  \"engine\": \"KOOPMAN-NEURALESE v1.0.0 Zero-Dependency Rust Operator & Mean-Field Game Core\",\n  \"runtime_ms\": {:.2},\n  \"claim_scope\": \"synthetic_quadratic_edmd_and_discrete_mean_field_density\",\n  \"koopman_spectral_edmd\": {{\n    \"observable_hilbert_dim\": {},\n    \"training_pairs\": {},\n    \"rollout_horizon_steps\": {},\n    \"linear_probe_rmse\": {:.6},\n    \"koopman_edmd_rmse\": {:.12},\n    \"precision_gain_x\": {:.1},\n    \"unstable_swarm_spectral_radius\": {:.4},\n    \"instability_bifurcation_detected\": {}\n  }},\n  \"lasry_lions_mean_field_nash_game\": {{\n    \"continuum_agent_scale\": \"normalized_population_density_no_individual_agents\",\n    \"network_states\": {},\n    \"horizon_steps\": {},\n    \"fixed_point_iters\": {},\n    \"nash_exploitability_residual\": {:.10},\n    \"max_population_conservation_err\": {:.14},\n    \"selfish_myopic_peak_congestion\": {:.5},\n    \"mfg_nash_peak_congestion\": {:.5},\n    \"bottleneck_congestion_reduction_pct\": {:.2},\n    \"selfish_social_cost\": {:.5},\n    \"mfg_nash_social_cost\": {:.5}\n  }}\n}}\n",
        ms,
        kp.observable_dim,
        kp.training_pairs,
        kp.rollout_horizon,
        kp.linear_probe_rmse,
        kp.koopman_edmd_rmse,
        kp.precision_gain_x,
        kp.dominant_spectral_radius,
        kp.instability_bifurcation_detected,
        mfg.num_states,
        mfg.horizon_t,
        mfg.fixed_point_iters,
        mfg.nash_exploitability,
        mfg.max_population_mass_err,
        mfg.selfish_myopic_peak_congestion,
        mfg.mfg_nash_peak_congestion,
        mfg.congestion_reduction_pct,
        mfg.selfish_social_cost,
        mfg.mfg_nash_social_cost
    );

    fs::write(out_dir.join("koopman_telemetry.json"), &report).map_err(|e| e.to_string())?;
    println!("{report}");
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let dir = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts"));
    if let Err(e) = run_verification(dir) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
