# Lean 4 verification for `koopman-neuralese`

Kernel-only Lean 4 model contribution (182-theorem suite snapshot) for the algebraic core of this repository.
Mirror/audit: https://github.com/song-nguyet/neuralese-lean-verify

## Run
```sh
cd lean
lake build
```

No `sorry`, no custom axiom, no native evaluation axiom; expected axioms are only `propext`, `Classical.choice`, `Quot.sound`.

## Key theorem names
koopman_linearity_add, koopman_linearity_smul, koopman_constant, koopman_zero, it_comm, koopman_pullback_iterate, edmd_exact_linearization, boltzmann_policy_normalized, fokker_planck_mass_two, nash_population_mass_conserved

## Scope
Reduced algebraic model; not a proof of equivalence to the full implementation or empirical claims. See AUDIT.md in neuralese-lean-verify.
