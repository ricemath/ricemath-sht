function coefficients = rotate(coefficients, top, alpha, beta, gamma)
%ROTATE Rotates coefficients in place. Euler angles alpha, beta and gamma are in radians.
%
%   coefficients = ricemath.sht.rotate(coefficients, top, alpha, beta, gamma)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     alpha: real scalar, unit radians
%     beta: real scalar, unit radians
%     gamma: real scalar, unit radians
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     coefficients: complex column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
coefficients = ricemath_sht_call('rotate', coefficients, top, alpha, beta, gamma);
end
