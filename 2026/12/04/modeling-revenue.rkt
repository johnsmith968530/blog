;; $Source: /home/x/Dropbox/2/src/blog/2026/12/04/RCS/modeling-revenue.rkt,v $
;; $Date: 2026/12/04 19:37:36 $
;; $Revision: 1.1 $

#lang racket/base

(provide log10-modeling-revenue)

;; Heuristic model of annual gross modeling and influencer
;; revenue (USD) as a function of Instagram follower count.
;;
;; R = 12000 * (F / 10000)^0.8
;;
;; Equivalently:
;; log10(R) = 0.879181246 + 0.8 * log10(F)
;;
;; These parameters are provisional estimates, not coefficients
;; fitted to empirical modeling-industry revenue data.
;;
;; Discussion, assumptions, and derivation:
;; https://chatgpt.com/c/6b13055a-918c-83e8-aeb0-703be9e0b21e

(define (log10-modeling-revenue log10-followers)
  (+ 0.879181246 (* 0.8 log10-followers)))

;; vim: set et ff=unix ft=racket nocp sts=2 sw=2 ts=2:
