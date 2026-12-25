function [gradient, curl] = vector_analysis(north, east, n_side, top, radius, iterations)
%VECTOR_ANALYSIS Writes gradient and curl coefficients from a wind map. `iterations` sets the refinement
%   count.
%
%   [gradient, curl] = ricemath.sht.vector_analysis(north, east, n_side, top, radius, iterations)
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
%     gradient: complex column vector
%     curl: complex column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[gradient, curl] = ricemath_sht_call('vector_analysis', north, east, n_side, top, radius, iterations);
end
