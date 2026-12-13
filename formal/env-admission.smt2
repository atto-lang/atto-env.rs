; Abstract CLI admission and observation model, not Rust/FFI verification.
(set-logic QF_LIA)
(declare-const cmd Int)
(declare-const argc Int)
(declare-const key Int)
(declare-const json-token Bool)
(declare-const ambient-json Bool)
(declare-const control-value Bool)
(declare-const present Bool)
(declare-const v1 Int)
(declare-const v2 Int)
; cmd=0 list, 1 get, other invalid. key=0..4 recognized, other invalid.
; argc counts operands including command; json-token means final --json.
(define-fun known () Bool (and (<= 0 key) (< key 5)))
(define-fun admitted () Bool (or (and (= cmd 0) (= argc (ite json-token 2 1))) (and (= cmd 1) known (= argc (ite json-token 3 2)))))
(define-fun emit-value () Bool (and admitted (= cmd 1) present (or json-token (not control-value))))
(define-fun observation ((value Int)) Int (ite emit-value value 0))
; Unknown settings cannot emit a value.
(push)
(assert (and (= cmd 1) (not known) emit-value))
(check-sat)
(pop)
; list observations are value-independent even for arbitrary different values.
(push)
(assert (and (= cmd 0) admitted (not (= (observation v1) (observation v2)))))
(check-sat)
(pop)
; Human output never emits control-valued data.
(push)
(assert (and (not json-token) control-value emit-value))
(check-sat)
(pop)
; No ambient JSON flag can alter argv-selected output mode.
(push)
(assert (not (= (ite ambient-json json-token json-token) json-token)))
(check-sat)
(pop)
; Positive control: an admitted explicit JSON read can emit a value.
(push)
(assert (and (= cmd 1) (= key 0) (= argc 3) json-token present control-value emit-value))
(check-sat)
(pop)
; Mutation control: ignoring the get admission gate would expose unknown keys.
(push)
(assert (and (= cmd 1) (not known) present json-token))
(check-sat)
(pop)
