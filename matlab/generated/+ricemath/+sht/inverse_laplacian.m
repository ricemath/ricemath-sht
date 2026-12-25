function coefficients = inverse_laplacian(coefficients, top, radius)
%INVERSE_LAPLACIAN Divides each coefficient by the Laplace eigenvalue, in place. Degree 0 becomes zero.
%
%   coefficients = ricemath.sht.inverse_laplacian(coefficients, top, radius)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     radius: real scalar, unit sample units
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
coefficients = ricemath_sht_call('inverse_laplacian', coefficients, top, radius);
end
