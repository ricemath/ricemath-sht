function [out, first] = wigner_3j_all(j1, j2, m1, m2)
%WIGNER_3J_ALL Writes the symbols for every j3. `first` receives the smallest j3.
%
%   [out, first] = ricemath.sht.wigner_3j_all(j1, j2, m1, m2)
%
%   Inputs:
%     j1: nonnegative integer scalar, unit count
%     j2: nonnegative integer scalar, unit count
%     m1: integer scalar (may be negative), unit sample units
%     m2: integer scalar (may be negative), unit sample units
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: column vector
%     first: column vector of counts
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, first] = ricemath_sht_call('wigner_3j_all', j1, j2, m1, m2);
end
