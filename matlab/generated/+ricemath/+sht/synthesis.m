function map = synthesis(coefficients, top, grid_kind, grid_count, grid_longitudes)
%SYNTHESIS Writes a real map, ring first and then longitude.
%
%   map = ricemath.sht.synthesis(coefficients, top, grid_kind, grid_count, grid_longitudes)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     grid_kind: integer scalar, unit count
%     grid_count: nonnegative integer scalar, unit count
%     grid_longitudes: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     map: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
map = ricemath_sht_call('synthesis', coefficients, top, grid_kind, grid_count, grid_longitudes);
end
