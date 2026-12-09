# CIPC101 — formula intake: Skolem and effective subspace (2026-12-09)

## Source formulas
Source revision: https://github.com/riccardobrasca/statements_12_07/tree/cf33598912f22fb27710f3dc09dba2623aa1c0af .
SkolemProblem.lean blob 90a89b8a4ed50cd3ced7b8ce78914ad581137b1e; EffectiveSubspace.lean blob d8bac596e7258b928c189842cb234cb181e6bb5d. The raw mathematical definitions are research inputs, not assertions of upstream proof.

### Recurrences
For N>0 the state is (u_k,...,u_{k+N-1}), and the step appends sum_{i=0}^{N-1} c_i u_{k+N-1-i}. Set a_i=c_{N-1-i} to obtain u_{k+N}=sum a_i u_{k+i}; characteristic polynomial X^N-sum a_i X^i. Let tower(0,x)=x and tower(h+1,x)=2^tower(h,x).

F=N!; P=((2F)^(F+1))!; R=N^2*(M+1)^P*(2P)^N*F*(N^N*(M+1)^N)^N.
T=(N+1)*(F+1)*2^(2^tower(4,2N+F+440))*(1+P*(M+1)+N*R+(N+1)*(F+1)*(2F^3)*(M+2))+R+1.
B(N,M)=(N+1)*P*(T+1)+N+P.
Proposed zero-search bound B; eventual periodic zero membership mod P after B. Positivity threshold signsExplicit(k,H)=tower(7,k!+H+490), for simple recurrences (separable characteristic polynomial with nonzero constant coefficient). These are the original symbolic formulas; not executed at their enormous numerical sizes.

### Height and hyperplane
For degree d=[K:Q], ||x||_v=max_i |x_i|_v, h(x)=log((prod infinite places w ||x||_w^mult(w))*(finite-place product ||x||_v))/d. Form height h(1,l), list height H_L=max_l h(1,l).
Use r independent linear forms at each place. Product LHS of normalized form evaluations at infinite places with multiplicities and selected finite places T is at most exp(-(r+1/(n+1))*d*h(x)).
S(r,R,d,n)=2^((16*(r+R+1))^(3*r+70)*(d+1)^7*(n+1)^6*(floor(log2((d+1)*(n+1)))+1)^7).
Additional hypothesis h(x)>S*(1+H_L+log|discriminant(K)|+sum_{v in T}log Norm(v)).
Proposed conclusion y nonzero, dot(y,x)=0, h(y)<=4^r*(r+1)^2*(1+H_L). This is an arithmetic-number-field construction, not directly a theorem about generic SAT tensors.

## New finite application: prime-valuation normalization and relaxed height bound
For positive integer factors f_j, W(x)=prod f_j(x), Z=2^free * sum_x W(x).
For each prime p, E_p(x)=sum_j v_p(f_j(x)), hence W(x)=prod p^E_p(x).
Compute a lower bound L_p<=min_x E_p(x) with min-sum mini-bucket elimination. Split a bucket into groups with at most 12 total Boolean variables; min_v sum_j g_j >= sum_groups min_v sum_{j in group}g_j. The relaxation holds pointwise on the remaining coordinates. By induction over elimination, L_p is a valid integer lower bound. Let D=prod p^L_p. Every summand is divisible by D.
Independently max-product mini-bucket elimination bounds U>=max_x W(x), by max_v prod g_j <= prod_groups max_v prod_{j in group}g_j for nonnegative functions. Bound B'=floor(min(B,2^(w+free)*U)/D), where B is the previous upper bound. The integer Q=Z/D lies in [0,B']. Reconstruct Q by CRT using primes not dividing D: Q mod q = (Z mod q)*(D^(-1) mod q) mod q. Once the product of moduli exceeds B', recover Z=D*Q. The bound follows from elementary inequalities; no unproved upstream theorem is needed. This is a new candidate adaptation, not the subspace theorem itself.

## Local exact measurements
Source artifact frontier-root, run 48185277801, artifact 16228962279; ZIP SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Each of four manifest CNFs SHA-256 checked and reconstructed independently from clauses. All 84 random positive small-system controls passed, checking both relaxation inequalities against full enumeration. All three known w28 counts divisible by D and quotient <= bound. No new full count was computed.

| Case | Original bound bits | Quotient bound bits (cap12) | Original primes | Required primes |
|---|---:|---:|---:|---:|
| w28 bank_r0 | 610 | 352 | 20 | 12 |
| w28 unseen_r1 | 494 | 248 | 16 | 8 |
| w28 unseen_r2 | 503 | 240 | 17 | 8 |
| w48 unseen_r2 | 1409 | 805 | 46 | 26 |

w48 exact input SHA256 7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9; D=2^171*3^75*5^11 (316 bits). B'=190005189757924025767624946851033974196454331771958212370800888152593519268071363759519607120040801469012729718038810406416222114626848760319180800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000. All selected 31-bit CRT primes are greater than 5. The provisional CIPC98 count has 1015 bits, divides by D with zero remainder, and the quotient has 670 bits, within the bound. This is only a consistency check, not independent CRT verification. The cap8 probe required 30 primes (913-bit quotient bound); cap12 requires 26 (805 bits). 46 -> 26 is 43.48% fewer primes, not a measured runtime reduction. The cap12 w48 measurement took about 0.71 seconds locally including extraction, valuation and bound work plus prime enumeration. Local script SHA256 554d43fe2ed241caae4023cdfa87de6c13ebd76ed23d5af667ed4a3063248320; JSON result SHA256 e39a27c7eaec1f676157e696b53616e3b105dc796900854f67d3fe88d90cb64a. Local Python/NumPy integer test, not Rust software acceptance; no hosted CIPC101 run or independently replayed certificate yet.

## Status
CIPC98 all 128 shards / 8192 slices completed, provisional count; 63449398649442 aggregate worker wall ns. CIPC99 original full-product CRT held budget: 46 primes, 2352 jobs projected. Tightened divisor/bound permits 26 primes, but the new audit still needs a separately measured admission decision; no assumption that fewer primes alone meets the existing 256-job cap. Keep the original count and evidence unmodified. Recurrence and hyperplane formulas are available as candidate discovery inputs. No P=NP claim.
