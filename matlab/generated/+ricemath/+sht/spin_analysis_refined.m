function [coefficients, residual, delta] = spin_analysis_refined(spin, map, n_side, top, iterations)
%SPIN_ANALYSIS_REFINED Writes coefficients with the stated number of residual corrections. It uses residual,
%   delta and scratch buffers.
%
%   [coefficients, residual, delta] = ricemath.sht.spin_analysis_refined(spin, map, n_side, top, iterations)
%
%   Inputs:
%     spin: integer scalar, unit count
%     map: complex vector (may be empty), unit sample units
%     n_side: nonnegative integer scalar, unit count
%     top: nonnegative integer scalar, unit count
%     iterations: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     coefficients: complex column vector
%     residual: complex column vector
%     delta: complex column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[coefficients, residual, delta] = ricemath_sht_call('spin_analysis_refined', spin, map, n_side, top, iterations);
end
