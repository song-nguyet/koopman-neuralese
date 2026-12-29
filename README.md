# KOOPMAN-NEURALESE — Finite Koopman EDMD & Mean-Field Routing Benchmarks

> 📖 **[Koopman-Neuralese Explained — full scientific explainer (EN/VI) / Giải thích khoa học đầy đủ song ngữ Anh–Việt](https://song-nguyet.github.io/koopman-neuralese-explained.html)**


> **Zenodo DOI:** [`10.5281/zenodo.25467773`](https://doi.org/10.5281/zenodo.25467773) (record version `1.0.0`; archived from the archive-only patch release `v1.0.1`).

<p align="center">
  <a href="https://github.com/song-nguyet/koopman-neuralese/actions"><img src="https://img.shields.io/github/actions/workflow/status/song-nguyet/koopman-neuralese/ci.yml?branch=main&label=Koopman%20%2B%20MFG%20Rust%20CI" alt="CI Status" /></a>
  <a href="https://song-nguyet.github.io/koopman-neuralese/"><img src="https://img.shields.io/badge/Live%20Koopman%20%2B%20MFG%20Studio-WASM%20SIMD-38bdf8" alt="Live Studio" /></a>
  <img src="https://img.shields.io/badge/Release-v1.0.0%20(Multi--OS%20%2B%20PDF)-10b981" alt="v1.0.0" />
  <img src="https://img.shields.io/badge/Rust%20Core-Zero%20External%20Crates-fbbf24" alt="Zero External Crates" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-a78bfa" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="assets/koopman_mfg_telemetry.png" alt="Koopman-Neuralese Verified Operator & Mean-Field Game Telemetry" width="100%" />
</p>

<p align="center">
  <b>Nine-observable EDMD and a seven-state mean-field routing fixture.</b><br/>
  <a href="https://song-nguyet.github.io/koopman-neuralese/"><b>🚀 Launch Live WASM SIMD128 Koopman &amp; Mean-Field Game Studio</b></a> •
  <a href="https://github.com/song-nguyet/koopman-neuralese/releases/download/v1.0.0/Koopman_MFG_Neuralese_Paper_v1.0.pdf"><b>📄 Download Compiled Paper PDF</b></a> •
  <a href="https://song-nguyet.github.io/"><b>🌐 @song-nguyet Unified Hub &amp; Live LLM Arena</b></a>
</p>

> **Part VI of the Post-Language Scientific AI ecosystem (originally released as the Hexalogy; current ecosystem: 13 repositories — see the hub):**
> 1. **[`neuralese-stego-sspj` `v2.0.0`](https://github.com/song-nguyet/neuralese-stego-sspj)** — Real `Qwen2.5-0.5B` $\leftrightarrow$ `SmolLM2-135M` Safetensors steganography & `SSPJ` firewall.
> 2. **[`holoneuralese` `v2.0.0`](https://github.com/song-nguyet/holoneuralese)** — Universal Unitary Fourier-Phase Torus Bus, Byzantine Riemannian Swarm Consensus & MCP Server.
> 3. **[`axiom-latentshark` `v2.0.0`](https://github.com/song-nguyet/axiom-latentshark)** — `.npcap` BBP Radar, Sparse Crosscoder Causal GDB & Inductive `Nat` Dependent-Type $\lambda C$ Kernel.
> 4. **[`sheaf-neuralese` `v2.0.0`](https://github.com/song-nguyet/sheaf-neuralese)** — Cellular Sheaf Cohomology $H^1(\mathcal{K};\mathcal{F})$, Polar Procrustes $O(d)$ Learner & $\mathbb{F}_2$ Persistent Homology.
> 5. **[`jko-neuralese` `v2.0.0`](https://github.com/song-nguyet/jko-neuralese)** — 1D/2D Wasserstein-2 Fokker–Planck JKO Flows, Entropic Schrödinger Bridges & Unified Monograph PDF.
> 6. **[`koopman-neuralese`](https://github.com/song-nguyet/koopman-neuralese)** — Finite EDMD and mean-field density evolution.
> **📋 Evidence status (Baseline 2026):** claim IDs, seeds, artifacts and limits live in the [claims ledger](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/CLAIMS.md); rerun instructions in [REPRO.md](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/REPRO.md). **External independent reproductions: 0** (2026-12-16). This repository is a **formal-model studio** (layer VI) on synthetic systems — not empirical neuralese evidence.

---

## Core Mathematical Engines (Zero-Dependency Rust + LLVM `wasm32` SIMD128)

1. **Finite Koopman EDMD (`crates/koopman-core/src/koopman_edmd.rs`):**
   - Fits a `9 × 9` linear operator on a designed quadratic dynamical system. On one held-out 25-step trajectory, RMSE is about `1.3e-11` versus `0.3911` for the two-state linear baseline. The result depends on the fixture and the chosen observables; it does not establish a general forecasting gain.
2. **Lasry–Lions Coupled HJB / Fokker–Planck Mean-Field Nash Games (`crates/koopman-core/src/mean_field_games.rs`):**
   - Evolves a normalized population density over seven states and four time steps, with no individual agents simulated. At 250 iterations the time-averaged L1 best-response density residual is `3.25e-7` (above the configured `1e-7` stopping threshold), and peak bottleneck density falls by `86.18%` relative to the congestion-blind baseline. The legacy `nash_exploitability_residual` field reports the density residual, not payoff regret.

---

## Giải Thích Chi Tiết Bằng Tiếng Việt

**KOOPMAN-NEURALESE** so sánh EDMD 9 hàm quan sát với baseline tuyến tính trên hệ bậc hai tổng hợp, và mô phỏng mật độ chuẩn hóa trên đồ thị 7 trạng thái.
- Mức giảm RMSE chỉ áp dụng cho quỹ đạo thử nghiệm đã chọn.
- Sai số `3.25e-7` là độ lệch mật độ L1 trung bình theo thời gian, không phải chênh lệch lợi ích Nash hay kết quả mô phỏng 10.000 tác tử.

## License
MIT License — see [LICENSE](LICENSE).
