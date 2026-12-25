function out = divergence(north, east, n_side, top, radius, iterations)
%DIVERGENCE Writes the coefficients of the divergence of a wind map.
%
%   out = ricemath.sht.divergence(north, east, n_side, top, radius, iterations)
%
%   Inputs:
%     north: real vector (may be empty), unit sample units
%     east: real vector (may be empty), unit sample units
%     n_side: nonnegative integer scalar, unit count
%     top: nonnegative integer scalar, unit count
%     radius: real scalar, unit sample units
%     iterations: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: complex column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('divergence', north, east, n_side, top, radius, iterations);
end
