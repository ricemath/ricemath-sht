function out = spin_column(spin, m, theta, len)
%SPIN_COLUMN Writes a spin-weighted column without the longitude factor. Theta is in radians.
%
%   out = ricemath.sht.spin_column(spin, m, theta, len)
%
%   Inputs:
%     spin: integer scalar, unit count
%     m: integer scalar, unit count
%     theta: real scalar, unit radians
%     len: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('spin_column', spin, m, theta, len);
end
