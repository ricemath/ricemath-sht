function out = decouple(k, n, c)
%DECOUPLE Solves the binned coupling matrix for the sky spectrum. A matrix that cannot be solved
%   gives an input error naming `k`.
%
%   out = ricemath.sht.decouple(k, n, c)
%
%   Inputs:
%     k: real vector (may be empty), unit sample units
%     n: nonnegative integer scalar, unit count
%     c: real vector (may be empty), unit sample units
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
out = ricemath_sht_call('decouple', k, n, c);
end
