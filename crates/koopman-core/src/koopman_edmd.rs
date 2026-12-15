//! Infinite-Dimensional Koopman Operator Spectral Linearization via Extended Dynamic Mode Decomposition (EDMD).
//!
//! Lifts strongly nonlinear latent multi-agent dynamics `h_{t+1} = F(h_t)` into a polynomial/Fourier
//! observable Hilbert dictionary `Psi(h) in R^M` where evolution becomes globally linear:
//!   `Psi(h_{t+1}) = K^T Psi(h_t)`
//! Solves `(G + reg * I) K = A` via exact Gaussian elimination with partial pivoting in zero-dependency Rust,
//! achieving orders-of-magnitude lower multi-step forecasting RMSE than linear state-space probes!

#[derive(Debug, Clone)]
pub struct KoopmanBenchmarkReport {
    pub observable_dim: usize,
    pub training_pairs: usize,
    pub rollout_horizon: usize,
    pub linear_probe_rmse: f64,
    pub koopman_edmd_rmse: f64,
    pub precision_gain_x: f64,
    pub dominant_spectral_radius: f64,
    pub instability_bifurcation_detected: bool,
}

/// Lifts a 2D latent state `(x1, x2)` into a 9-dimensional nonlinear Koopman observable vector:
/// `Psi(x1, x2) = [1, x1, x2, x1^2, x1*x2, x2^2, x1^3, x1^2*x2, x2^3]`.
pub fn lift_observables_2d(x1: f64, x2: f64) -> [f64; 9] {
    let x1_sq = x1 * x1;
    let x2_sq = x2 * x2;
    [
        1.0,
        x1,
        x2,
        x1_sq,
        x1 * x2,
        x2_sq,
        x1_sq * x1,
        x1_sq * x2,
        x2_sq * x2,
    ]
}

/// Solves dense linear system `M * X = B` (`M: [n x n]`, `B: [n x nrhs]`) via Gaussian elimination
/// with partial pivoting in pure zero-dependency Rust.
pub fn solve_linear_system(m: &[f64], b: &[f64], n: usize, nrhs: usize) -> Vec<f64> {
    assert_eq!(m.len(), n * n);
    assert_eq!(b.len(), n * nrhs);
    let mut a = m.to_vec();
    let mut rhs = b.to_vec();

    for col in 0..n {
        let mut piv = col;
        let mut max_val = a[col * n + col].abs();
        for row in (col + 1)..n {
            let v = a[row * n + col].abs();
            if v > max_val {
                max_val = v;
                piv = row;
            }
        }
        if piv != col {
            for c in 0..n {
                a.swap(col * n + c, piv * n + c);
            }
            for c in 0..nrhs {
                rhs.swap(col * nrhs + c, piv * nrhs + c);
            }
        }
        let diag = a[col * n + col];
        let inv_d = if diag.abs() > 1e-15 { 1.0 / diag } else { 0.0 };
        for row in (col + 1)..n {
            let factor = a[row * n + col] * inv_d;
            if factor == 0.0 {
                continue;
            }
            a[row * n + col] = 0.0;
            for c in (col + 1)..n {
                a[row * n + c] -= factor * a[col * n + c];
            }
            for c in 0..nrhs {
                rhs[row * nrhs + c] -= factor * rhs[col * nrhs + c];
            }
        }
    }

    let mut x = vec![0.0; n * nrhs];
    for i in (0..n).rev() {
        let diag = a[i * n + i];
        let inv_d = if diag.abs() > 1e-15 { 1.0 / diag } else { 0.0 };
        for c in 0..nrhs {
            let mut sum = rhs[i * nrhs + c];
            for j in (i + 1)..n {
                sum -= a[i * n + j] * x[j * nrhs + c];
            }
            x[i * nrhs + c] = sum * inv_d;
        }
    }
    x
}

/// Nonlinear slow-manifold latent reasoning dynamical system (Brunton-Proctor-Kutz quadratic invariant manifold):
///   `x1_{t+1} = mu * x1_t`
///   `x2_{t+1} = lam * (x2_t - gamma * x1_t^2) + gamma * mu^2 * x1_t^2`
pub fn step_nonlinear_latent_manifold(x1: f64, x2: f64, mu: f64, lam: f64, gamma: f64) -> (f64, f64) {
    let nx1 = mu * x1;
    let nx2 = lam * (x2 - gamma * x1 * x1) + gamma * mu * mu * x1 * x1;
    (nx1, nx2)
}

/// Power iteration spectral radius estimator for an `m x m` operator.
fn estimate_spectral_radius(mat: &[f64], m: usize) -> f64 {
    let mut v = vec![1.0 / (m as f64).sqrt(); m];
    let mut norm = 1.0;
    for _ in 0..45 {
        let mut nv = vec![0.0; m];
        for i in 0..m {
            let mut s = 0.0;
            for j in 0..m {
                s += mat[i * m + j] * v[j];
            }
            nv[i] = s;
        }
        norm = nv.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-15);
        for x in &mut nv {
            *x /= norm;
        }
        v = nv;
    }
    norm
}

/// Fits both a standard 2D Linear State-Space Probe and a 9D Lifted Koopman EDMD Operator
/// on short 1-step trajectory pairs and evaluates 25-step unseen multi-step rollout accuracy,
/// plus tests spectral bifurcation detection on an unstable runaway swarm regime!
pub fn run_koopman_vs_linear_benchmark() -> KoopmanBenchmarkReport {
    let (mu, lam, gamma) = (0.94_f64, 0.76_f64, 1.85_f64);
    let obs_dim = 9_usize;

    // Collect 160 training pairs across diverse initial latent states in [-1.4, 1.4]^2
    let mut pairs = Vec::new();
    for ix in 0..10 {
        for iy in 0..16 {
            let x1 = -1.35 + 2.70 * (ix as f64) / 9.0;
            let x2 = -1.35 + 2.70 * (iy as f64) / 15.0;
            let (nx1, nx2) = step_nonlinear_latent_manifold(x1, x2, mu, lam, gamma);
            pairs.push(((x1, x2), (nx1, nx2)));
        }
    }
    let n_tr = pairs.len();

    // 1. Fit standard Linear State-Space Probe `X_next = X * W_lin` (`2 x 2`)
    let mut g_lin = vec![1e-8, 0.0, 0.0, 1e-8];
    let mut a_lin = vec![0.0; 4];
    for &((x1, x2), (nx1, nx2)) in &pairs {
        g_lin[0] += x1 * x1;
        g_lin[1] += x1 * x2;
        g_lin[2] += x2 * x1;
        g_lin[3] += x2 * x2;

        a_lin[0] += x1 * nx1;
        a_lin[1] += x1 * nx2;
        a_lin[2] += x2 * nx1;
        a_lin[3] += x2 * nx2;
    }
    let w_lin = solve_linear_system(&g_lin, &a_lin, 2, 2);

    // 2. Fit Koopman EDMD Operator `(G_psi + reg*I) K = A_psi` (`9 x 9`)
    let mut g_psi = vec![0.0; obs_dim * obs_dim];
    let mut a_psi = vec![0.0; obs_dim * obs_dim];
    for i in 0..obs_dim {
        g_psi[i * obs_dim + i] = 1e-10;
    }
    for &((x1, x2), (nx1, nx2)) in &pairs {
        let p0 = lift_observables_2d(x1, x2);
        let p1 = lift_observables_2d(nx1, nx2);
        for i in 0..obs_dim {
            for j in 0..obs_dim {
                g_psi[i * obs_dim + j] += p0[i] * p0[j];
                a_psi[i * obs_dim + j] += p0[i] * p1[j];
            }
        }
    }
    // `k_mat[i * obs_dim + j]` maps `psi_t` -> `psi_{t+1}[j] = sum_i psi_t[i] * k_mat[i, j]`!
    let k_mat = solve_linear_system(&g_psi, &a_psi, obs_dim, obs_dim);

    // 3. Evaluate 25-step closed-loop rollout on unseen high-curvature initial state (1.28, -0.95)
    let horizon = 25_usize;
    let (mut tx1, mut tx2) = (1.28_f64, -0.95_f64);
    let (mut lx1, mut lx2) = (tx1, tx2);
    let mut psi_curr = lift_observables_2d(tx1, tx2).to_vec();

    let mut err_lin_sq = 0.0;
    let mut err_koop_sq = 0.0;

    for _ in 0..horizon {
        let (nt1, nt2) = step_nonlinear_latent_manifold(tx1, tx2, mu, lam, gamma);
        tx1 = nt1;
        tx2 = nt2;

        // Linear rollout
        let nl1 = lx1 * w_lin[0] + lx2 * w_lin[2];
        let nl2 = lx1 * w_lin[1] + lx2 * w_lin[3];
        lx1 = nl1;
        lx2 = nl2;
        err_lin_sq += (lx1 - tx1).powi(2) + (lx2 - tx2).powi(2);

        // Linear evolution strictly in Koopman Hilbert space (NO nonlinear re-lifting!)
        let mut psi_next = vec![0.0; obs_dim];
        for j in 0..obs_dim {
            let mut s = 0.0;
            for i in 0..obs_dim {
                s += psi_curr[i] * k_mat[i * obs_dim + j];
            }
            psi_next[j] = s;
        }
        psi_curr = psi_next;
        let kx1 = psi_curr[1];
        let kx2 = psi_curr[2];
        err_koop_sq += (kx1 - tx1).powi(2) + (kx2 - tx2).powi(2);
    }

    let rmse_lin = (err_lin_sq / (2 * horizon) as f64).sqrt();
    let rmse_koop = (err_koop_sq / (2 * horizon) as f64).sqrt();

    // 4. Koopman Spectral Bifurcation check on supercritical runaway swarm (`mu_unstable = 1.12 > 1.0`)
    // Evaluated in the 8-D non-constant Koopman observable subspace `Psi_{1..9}(h)` over an 8x8 2D grid.
    let m_u = obs_dim - 1;
    let mut g_u = vec![0.0; m_u * m_u];
    let mut a_u = vec![0.0; m_u * m_u];
    for d in 0..m_u {
        g_u[d * m_u + d] = 1e-10;
    }
    for ix in 0..8 {
        for iy in 0..8 {
            let u1 = -0.75 + 1.50 * (ix as f64) / 7.0;
            let u2 = -0.75 + 1.50 * (iy as f64) / 7.0;
            let (nu1, nu2) = step_nonlinear_latent_manifold(u1, u2, 1.12, 1.04, 0.50);
            let p0 = lift_observables_2d(u1, u2);
            let p1 = lift_observables_2d(nu1, nu2);
            for i in 0..m_u {
                for j in 0..m_u {
                    g_u[i * m_u + j] += p0[i + 1] * p0[j + 1];
                    a_u[i * m_u + j] += p0[i + 1] * p1[j + 1];
                }
            }
        }
    }
    let k_unstable = solve_linear_system(&g_u, &a_u, m_u, m_u);
    let rho_spec = estimate_spectral_radius(&k_unstable, m_u);

    KoopmanBenchmarkReport {
        observable_dim: obs_dim,
        training_pairs: n_tr,
        rollout_horizon: horizon,
        linear_probe_rmse: rmse_lin,
        koopman_edmd_rmse: rmse_koop,
        precision_gain_x: rmse_lin / rmse_koop.max(1e-15),
        dominant_spectral_radius: rho_spec,
        instability_bifurcation_detected: rho_spec > 1.05,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_koopman_edmd_crushes_linear_probe_on_nonlinear_manifold() {
        let rep = run_koopman_vs_linear_benchmark();
        assert!(
            rep.linear_probe_rmse > 0.25,
            "Linear probe must fail on quadratic manifold, got {}",
            rep.linear_probe_rmse
        );
        assert!(
            rep.koopman_edmd_rmse < 1e-6,
            "Koopman EDMD must linearize quadratic manifold exactly, got {}",
            rep.koopman_edmd_rmse
        );
        assert!(rep.precision_gain_x > 100_000.0);
        assert!(rep.instability_bifurcation_detected);
    }
}
