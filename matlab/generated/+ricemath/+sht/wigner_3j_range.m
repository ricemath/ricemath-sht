function out = wigner_3j_range(j1, j2, m1, m2)
%WIGNER_3J_RANGE Returns the smallest j3 and the count of j3 values. `out` has 2 elements.
%
%   out = ricemath.sht.wigner_3j_range(j1, j2, m1, m2)
%
%   Inputs:
%     j1: nonnegative integer scalar, unit count
%     j2: nonnegative integer scalar, unit count
%     m1: integer scalar (may be negative), unit sample units
%     m2: integer scalar (may be negative), unit sample units
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: column vector of counts
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('wigner_3j_range', j1, j2, m1, m2);
end
