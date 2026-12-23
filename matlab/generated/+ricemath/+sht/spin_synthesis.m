function map = spin_synthesis(spin, coefficients, top, n_side)
%SPIN_SYNTHESIS Writes the complex map on equal-area rings.
%
%   map = ricemath.sht.spin_synthesis(spin, coefficients, top, n_side)
%
%   Inputs:
%     spin: integer scalar, unit count
%     coefficients: complex vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     n_side: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     map: complex column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
map = ricemath_sht_call('spin_synthesis', spin, coefficients, top, n_side);
end
