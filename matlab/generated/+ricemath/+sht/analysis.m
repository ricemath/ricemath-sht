function coefficients = analysis(map, grid_kind, grid_count, grid_longitudes, top)
%ANALYSIS Writes the nonnegative-order harmonic coefficients of a real map.
%
%   coefficients = ricemath.sht.analysis(map, grid_kind, grid_count, grid_longitudes, top)
%
%   Inputs:
%     map: real vector (may be empty), unit sample units
%     grid_kind: integer scalar, unit count
%     grid_count: nonnegative integer scalar, unit count
%     grid_longitudes: nonnegative integer scalar, unit count
%     top: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     coefficients: complex column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
coefficients = ricemath_sht_call('analysis', map, grid_kind, grid_count, grid_longitudes, top);
end
