function out = gaunt(l1, l2, l3, m1, m2, m3)
%GAUNT Returns the Gaunt coefficient of three spherical harmonics.
%
%   out = ricemath.sht.gaunt(l1, l2, l3, m1, m2, m3)
%
%   Inputs:
%     l1: nonnegative integer scalar, unit count
%     l2: nonnegative integer scalar, unit count
%     l3: nonnegative integer scalar, unit count
%     m1: integer scalar (may be negative), unit sample units
%     m2: integer scalar (may be negative), unit sample units
%     m3: integer scalar (may be negative), unit sample units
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
out = ricemath_sht_call('gaunt', l1, l2, l3, m1, m2, m3);
end
