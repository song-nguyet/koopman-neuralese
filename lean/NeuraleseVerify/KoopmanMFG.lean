import NeuraleseVerify.Basic

/-!
# Koopman-Neuralese — Koopman linearity, EDMD exact linearization, mean-field flow

Formal cores of `koopman_edmd.rs` and `mean_field_games.rs`:
* the Koopman pullback operator `K_F g = g ∘ F` is linear on observable
  functions over `Rat`;
* if a finite-dimensional lifted representation `Ψ` satisfies
  `T(Ψ(x)) = Ψ(F(x))`, then iterating the *linear* map `T` exactly reproduces
  arbitrary-step nonlinear rollouts: `Tⁿ(Ψ(x)) = Ψ(Fⁿ(x))` (EDMD, for any
  state type and any observable dimension);
* the Boltzmann–Nash policy normalises to a probability row;
* the forward Fokker–Planck update preserves total population mass.
-/

namespace Neuralese.Koopman

def addFn {α : Type} (g h : α → Rat) : α → Rat := fun x => g x + h x
def smulFn {α : Type} (c : Rat) (g : α → Rat) : α → Rat := fun x => c * g x

/-- Koopman operator `(K_F g)(x) = g(F x)`. -/
def pullback {α : Type} (F : α → α) (g : α → Rat) : α → Rat := fun x => g (F x)

theorem koopman_linearity_add {α : Type} (F : α → α) (g h : α → Rat) :
    pullback F (addFn g h) = addFn (pullback F g) (pullback F h) := by
  funext x; rfl

theorem koopman_linearity_smul {α : Type} (F : α → α) (c : Rat) (g : α → Rat) :
    pullback F (smulFn c g) = smulFn c (pullback F g) := by
  funext x; rfl

theorem koopman_constant {α : Type} (F : α → α) (c : Rat) :
    pullback F (fun _ => c) = fun _ => c := rfl

theorem koopman_zero {α : Type} (F : α → α) :
    pullback F (fun _ => 0) = fun _ => 0 := rfl

/-- Generic function iteration. -/
def it {α : Type} (f : α → α) : Nat → α → α
  | 0, x => x
  | n + 1, x => f (it f n x)

theorem it_comm {α : Type} (F : α → α) : ∀ (n : Nat) (x : α),
    it F n (F x) = F (it F n x) := by
  intro n
  induction n with
  | zero => intro x; rfl
  | succ n ih =>
    intro x
    simp only [it]
    rw [ih x]

theorem koopman_pullback_iterate {α : Type} (F : α → α) (g : α → Rat) (n : Nat) :
    it (pullback F) n g = fun x => g (it F n x) := by
  induction n generalizing g with
  | zero => rfl
  | succ n ih =>
    funext x
    simp only [it, pullback]
    rw [ih g]
    change g (it F n (F x)) = g (F (it F n x))
    rw [it_comm F n x]

/-- Finite-dimensional EDMD linear evolution theorem: if `T(Ψ(x)) = Ψ(F(x))`
for all states, then the linear map `T` predicts the nonlinear rollout at every
horizon `n`. -/
theorem edmd_exact_linearization {α : Type} {m : Nat}
    (F : α → α) (Ψ : α → Fin m → Rat) (T : (Fin m → Rat) → (Fin m → Rat))
    (hT : ∀ x, T (Ψ x) = Ψ (F x)) :
    ∀ (n : Nat) (x : α), it T n (Ψ x) = Ψ (it F n x) := by
  intro n
  induction n with
  | zero => intro x; rfl
  | succ n ih =>
    intro x
    simp only [it]
    rw [ih x, hT]

/-- Boltzmann–Nash policy on two actions normalises to one. -/
def policy (w0 w1 : Rat) : Rat × Rat :=
  (w0 / (w0 + w1), w1 / (w0 + w1))

theorem boltzmann_policy_normalized (w0 w1 : Rat) (h : w0 + w1 ≠ 0) :
    (policy w0 w1).1 + (policy w0 w1).2 = 1 := by
  simp [policy]
  grind

/-- Forward Fokker–Planck mass conservation for a 2-state crowd. -/
theorem fokker_planck_mass_two (a b p00 p01 p10 p11 : Rat)
    (h01 : p00 + p01 = 1) (h11 : p10 + p11 = 1) :
    (a * p00 + b * p10) + (a * p01 + b * p11) = a + b := by
  grind

/-- Total population mass is invariant under the Boltzmann–Nash feedback
update when each row sums to one. -/
theorem nash_population_mass_conserved (a b : Rat)
    (w00 w01 w10 w11 : Rat)
    (h0 : w00 + w01 ≠ 0) (h1 : w10 + w11 ≠ 0) :
    (a * (policy w00 w01).1 + b * (policy w10 w11).1) +
    (a * (policy w00 w01).2 + b * (policy w10 w11).2) = a + b := by
  have e0 : (policy w00 w01).1 + (policy w00 w01).2 = 1 :=
    boltzmann_policy_normalized w00 w01 h0
  have e1 : (policy w10 w11).1 + (policy w10 w11).2 = 1 :=
    boltzmann_policy_normalized w10 w11 h1
  grind

/-- The 9-dimensional quadratic/cubic lift of `koopman_edmd.rs` has the
advertised dimension. -/
def lift9 (x1 x2 : Rat) : List Rat :=
  [1, x1, x2, x1^2, x1*x2, x2^2, x1^3, x1^2*x2, x2^3]

theorem lift9_length (x1 x2 : Rat) : (lift9 x1 x2).length = 9 := by
  simp [lift9]

/-- Koopman pullback composes contravariantly: `K_F K_G = K_{G ∘ F}`. -/
theorem pullback_comp {α : Type} (F G : α → α) (g : α → Rat) :
    pullback F (pullback G g) = pullback (fun x => G (F x)) g := by
  funext x; rfl

/-- Semigroup property of function iteration. -/
theorem it_add {α : Type} (f : α → α) (m n : Nat) (x : α) :
    it f (m + n) x = it f m (it f n x) := by
  induction m with
  | zero => simp [it]
  | succ m ih =>
    simp only [Nat.succ_add, it, ih]

/-- Forward Fokker–Planck mass conservation for a 3-state crowd. -/
theorem fokker_planck_mass_three
    (a b c p00 p01 p02 p10 p11 p12 p20 p21 p22 : Rat)
    (h0 : p00 + p01 + p02 = 1)
    (h1 : p10 + p11 + p12 = 1)
    (h2 : p20 + p21 + p22 = 1) :
    (a * p00 + b * p10 + c * p20) +
    (a * p01 + b * p11 + c * p21) +
    (a * p02 + b * p12 + c * p22) = a + b + c := by
  grind

theorem it_zero {α : Type} (f : α → α) (x : α) : it f 0 x = x := rfl

theorem it_one {α : Type} (f : α → α) (x : α) : it f 1 x = f x := rfl

theorem pullback_id {α : Type} (g : α → Rat) : pullback (fun x => x) g = g := rfl

theorem boltzmann_policy_nonneg (w0 w1 : Rat)
    (h0 : 0 ≤ w0) (h1 : 0 ≤ w1) (h : w0 + w1 ≠ 0) :
    0 ≤ (policy w0 w1).1 ∧ 0 ≤ (policy w0 w1).2 := by
  have hs : 0 < w0 + w1 := by grind
  unfold policy
  constructor
  · exact rat_div_nonneg h0 hs
  · exact rat_div_nonneg h1 hs

end Neuralese.Koopman
