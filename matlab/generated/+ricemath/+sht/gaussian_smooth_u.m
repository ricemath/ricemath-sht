function [coefficients, uncertainty] = gaussian_smooth_u(coefficients, std_dev, top, radius, sigma)
%GAUSSIAN_SMOOTH_U Like rm_sht_gaussian_smooth, with exact variances.
%
%   [coefficients, uncertainty] = ricemath.sht.gaussian_smooth_u(coefficients, std_dev, top, radius, sigma)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     radius: real scalar, unit sample units
%     sigma: real scalar, unit sample units
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     coefficients: complex column vector
%     uncertainty: n-by-3 array of variance of re, variance of im and covariance
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[coefficients, uncertainty] = ricemath_sht_call('gaussian_smooth_u', coefficients, std_dev, top, radius, sigma);
end
