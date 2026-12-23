function out = spin_value(spin, m, degree, theta)
%SPIN_VALUE Returns one spin-weighted value without the longitude factor. Theta is in radians.
%
%   out = ricemath.sht.spin_value(spin, m, degree, theta)
%
%   Inputs:
%     spin: integer array, unit count
%     m: integer array, unit count
%     degree: nonnegative integer array, unit count
%     theta: real array, unit radians
%   A scalar input is broadcast. The other inputs must share one size.
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: array of the input size.
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('spin_value', spin, m, degree, theta);
end
