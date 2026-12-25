function out = clebsch_gordan(j1, m1, j2, m2, j, m)
%CLEBSCH_GORDAN Returns one Clebsch-Gordan coefficient.
%
%   out = ricemath.sht.clebsch_gordan(j1, m1, j2, m2, j, m)
%
%   Inputs:
%     j1: nonnegative integer scalar, unit count
%     m1: integer scalar (may be negative), unit sample units
%     j2: nonnegative integer scalar, unit count
%     m2: integer scalar (may be negative), unit sample units
%     j: nonnegative integer scalar, unit count
%     m: integer scalar (may be negative), unit sample units
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('clebsch_gordan', j1, m1, j2, m2, j, m);
end
