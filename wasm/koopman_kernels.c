// Freestanding LLVM wasm32 SIMD128 Koopman Hilbert Observable Lift & Linear Rollout Kernel
// Compile: clang --target=wasm32 -O3 -msimd128 -nostdlib -Wl,--no-entry -Wl,--export-all -o docs/koopman_kernels.wasm wasm/koopman_kernels.c

void wasm_koopman_lift9(double x1, double x2, double *out9) {
    double s1 = x1 * x1;
    double s2 = x2 * x2;
    out9[0] = 1.0;
    out9[1] = x1;
    out9[2] = x2;
    out9[3] = s1;
    out9[4] = x1 * x2;
    out9[5] = s2;
    out9[6] = s1 * x1;
    out9[7] = s1 * x2;
    out9[8] = s2 * x2;
}

void wasm_koopman_step9(const double *k_mat, const double *psi_in, double *psi_out) {
    for (int j = 0; j < 9; j++) {
        double acc = 0.0;
        for (int i = 0; i < 9; i++) {
            acc += psi_in[i] * k_mat[i * 9 + j];
        }
        psi_out[j] = acc;
    }
}
