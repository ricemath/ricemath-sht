function [map, variance] = spin_synthesis_u(spin, coefficients, std_dev, top, n_side)
%SPIN_SYNTHESIS_U Writes the complex map with exact variances and covariances.
%
%   [map, variance] = ricemath.sht.spin_synthesis_u(spin, coefficients, std_dev, top, n_side)
%
%   Inputs:
%     spin: integer scalar, unit count
%     coefficients: complex vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     n_side: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     map: complex column vector
%     variance: n-by-3 array of variance of re, variance of im and covariance
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[map, variance] = ricemath_sht_call('spin_synthesis_u', spin, coefficients, std_dev, top, n_side);
end
