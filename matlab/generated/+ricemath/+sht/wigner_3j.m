function out = wigner_3j(j1, j2, j3, m1, m2, m3)
%WIGNER_3J Returns one Wigner 3j symbol. A forbidden combination gives 0.
%
%   out = ricemath.sht.wigner_3j(j1, j2, j3, m1, m2, m3)
%
%   Inputs:
%     j1: nonnegative integer scalar, unit count
%     j2: nonnegative integer scalar, unit count
%     j3: nonnegative integer scalar, unit count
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
out = ricemath_sht_call('wigner_3j', j1, j2, j3, m1, m2, m3);
end
