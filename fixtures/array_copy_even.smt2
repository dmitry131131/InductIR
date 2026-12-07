; Copy the even-indexed elements of an input array, then check the result.
; scan(phase, i, n, src, dst) uses phase 0 for copying and phase 1 for checking.
(set-logic HORN)
(declare-rel scan (Int Int Int (Array Int Int) (Array Int Int)))
(declare-rel error ())
(declare-var i Int)
(declare-var n Int)
(declare-var src (Array Int Int))
(declare-var dst (Array Int Int))

(rule (=> (>= n 0)
          (scan 0 0 n src dst)))

(rule (=> (and (scan 0 i n src dst) (< i n))
          (scan 0 (+ i 1) n src (store dst i (select src (* 2 i))))))

(rule (=> (and (scan 0 i n src dst) (= i n))
          (scan 1 0 n src dst)))

(rule (=> (and (scan 1 i n src dst) (< i n))
          (scan 1 (+ i 1) n src dst)))

(rule (=> (and (scan 1 i n src dst)
               (< i n)
               (not (= (select dst i) (select src (* 2 i)))))
          error))

(query error)
