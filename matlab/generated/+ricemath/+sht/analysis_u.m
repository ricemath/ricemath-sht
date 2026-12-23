function [coefficients, variance] = analysis_u(map, std_dev, grid_kind, grid_count, grid_longitudes, top)
%ANALYSIS_U Writes analysis values and complex variances and covariances.
%
%   [coefficients, variance] = ricemath.sht.analysis_u(map, std_dev, grid_kind, grid_count, grid_longitudes, top)
%
%   Inputs:
%     map: real vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%     grid_kind: integer scalar, unit count
%     grid_count: nonnegative integer scalar, unit count
%     grid_longitudes: nonnegative integer scalar, unit count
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
[coefficients, variance] = ricemath_sht_call('analysis_u', map, std_dev, grid_kind, grid_count, grid_longitudes, top);
end
