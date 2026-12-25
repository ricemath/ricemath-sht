function [north, east] = gradient_field(coefficients, top, radius, n_side)
%GRADIENT_FIELD Writes the north and east parts of the gradient of a scalar field.
%
%   [north, east] = ricemath.sht.gradient_field(coefficients, top, radius, n_side)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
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
[north, east] = ricemath_sht_call('gradient_field', coefficients, top, radius, n_side);
end
