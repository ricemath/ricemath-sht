function coefficients = gaussian_smooth(coefficients, top, radius, sigma)
%GAUSSIAN_SMOOTH Smooths the coefficients with a Gaussian of width `sigma` in radians, in place.
%
%   coefficients = ricemath.sht.gaussian_smooth(coefficients, top, radius, sigma)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     radius: real scalar, unit sample units
%     sigma: real scalar, unit sample units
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
coefficients = ricemath_sht_call('gaussian_smooth', coefficients, top, radius, sigma);
end
