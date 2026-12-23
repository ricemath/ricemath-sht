function out = legendre_value(m, degree, x)
%LEGENDRE_VALUE Returns the normalized associated Legendre value at cosine x.
%
%   out = ricemath.sht.legendre_value(m, degree, x)
%
%   Inputs:
%     m: nonnegative integer array, unit count
%     degree: nonnegative integer array, unit count
%     x: real array, unit dimensionless
%   A scalar input is broadcast. The other inputs must share one size.
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: array of the input size.
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('legendre_value', m, degree, x);
end
