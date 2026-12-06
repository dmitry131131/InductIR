; A counter starts at zero and stops when it reaches ten.
(set-logic HORN)
(declare-rel loop (Int))
(declare-rel error ())
(declare-var i Int)
(rule (loop 0))
(rule (=> (and (loop i) (< i 10)) (loop (+ i 1))))
(rule (=> (and (loop i) (> i 10)) error))
(query error)
