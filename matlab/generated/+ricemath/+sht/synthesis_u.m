function [map, uncertainty] = synthesis_u(coefficients, std_dev, top, grid_kind, grid_count, grid_longitudes)
%SYNTHESIS_U Writes synthesis values and their standard uncertainties.
%
%   [map, uncertainty] = ricemath.sht.synthesis_u(coefficients, std_dev, top, grid_kind, grid_count, grid_longitudes)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     grid_kind: integer scalar, unit count
%     grid_count: nonnegative integer scalar, unit count
%     grid_longitudes: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     map: column vector
%     uncertainty: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[map, uncertainty] = ricemath_sht_call('synthesis_u', coefficients, std_dev, top, grid_kind, grid_count, grid_longitudes);
end
