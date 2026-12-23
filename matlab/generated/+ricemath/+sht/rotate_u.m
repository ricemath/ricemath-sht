function [coefficients, uncertainty] = rotate_u(coefficients, std_dev, top, alpha, beta, gamma)
%ROTATE_U Rotates coefficients in place and writes complex variances and covariances.
%
%   [coefficients, uncertainty] = ricemath.sht.rotate_u(coefficients, std_dev, top, alpha, beta, gamma)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     alpha: real scalar, unit radians
%     beta: real scalar, unit radians
%     gamma: real scalar, unit radians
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
[coefficients, uncertainty] = ricemath_sht_call('rotate_u', coefficients, std_dev, top, alpha, beta, gamma);
end
