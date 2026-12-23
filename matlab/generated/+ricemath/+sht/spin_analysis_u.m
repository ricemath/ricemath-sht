function [coefficients, variance] = spin_analysis_u(spin, map, std_dev, n_side, top)
%SPIN_ANALYSIS_U Writes coefficients with exact variances and covariances.
%
%   [coefficients, variance] = ricemath.sht.spin_analysis_u(spin, map, std_dev, n_side, top)
%
%   Inputs:
%     spin: integer scalar, unit count
%     map: complex vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%     n_side: nonnegative integer scalar, unit count
%     top: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     coefficients: complex column vector
%     variance: n-by-3 array of variance of re, variance of im and covariance
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[coefficients, variance] = ricemath_sht_call('spin_analysis_u', spin, map, std_dev, n_side, top);
end
