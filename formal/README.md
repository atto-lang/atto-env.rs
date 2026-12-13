# Environment CLI admission model

MODEL_ONLY. Executed locally using libZ3 4.13.3.0 (Z3_eval_smtlib2_string).
Reproduce with `z3 formal/env-admission.smt2`. Expected results in order:
unsat, unsat, unsat, unsat, sat, sat.
Model blob SHA: 2a00e8b04d97da2297418fbc11cc25b72cac61a3.

The abstraction assumes correct classification of commands, allowlisted keys, final JSON option, and control-character predicate. The fourth property checks the explicitly modeled argv-only selection rule, not upstream parser behavior. The last two satisfiable cases check that admitted JSON reads and a weakened admission predicate are reachable. The model omits help/version, native OS argument decoding, FFI behavior, actual I/O, environment changes and dependency/toolchain behavior. This is neither a Rust refinement proof nor execution evidence; the process tests independently exercise these boundaries.
