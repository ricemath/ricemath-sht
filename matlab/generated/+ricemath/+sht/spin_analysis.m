function coefficients = spin_analysis(spin, map, n_side, top)
%SPIN_ANALYSIS Writes signed-order coefficients from an equal-area complex map.
%
%   coefficients = ricemath.sht.spin_analysis(spin, map, n_side, top)
%
%   Inputs:
%     spin: integer scalar, unit count
%     map: complex vector (may be empty), unit sample units
%     n_side: nonnegative integer scalar, unit count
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
coefficients = ricemath_sht_call('spin_analysis', spin, map, n_side, top);
end
