function [north, east] = vector_synthesis(gradient, curl, top, radius, n_side)
%VECTOR_SYNTHESIS Writes the north and east parts of a wind map from gradient and curl coefficients. Units
%   follow `radius`.
%
%   [north, east] = ricemath.sht.vector_synthesis(gradient, curl, top, radius, n_side)
%
%   Inputs:
%     gradient: complex vector (may be empty), unit sample units
%     curl: complex vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     radius: real scalar, unit sample units
%     n_side: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     north: column vector
%     east: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[north, east] = ricemath_sht_call('vector_synthesis', gradient, curl, top, radius, n_side);
end
