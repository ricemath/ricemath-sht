function out = wigner_d(l, beta)
%WIGNER_D Writes the (2l+1) squared Wigner matrix, row first. Beta is in radians.
%
%   out = ricemath.sht.wigner_d(l, beta)
%
%   Inputs:
%     l: nonnegative integer scalar, unit count
%     beta: real scalar, unit radians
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
out = ricemath_sht_call('wigner_d', l, beta);
end
