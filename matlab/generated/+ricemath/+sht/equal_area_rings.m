function out = equal_area_rings(n_side)
%EQUAL_AREA_RINGS Writes triples of cosine, pixel count and first longitude in radians.
%
%   out = ricemath.sht.equal_area_rings(n_side)
%
%   Inputs:
%     n_side: nonnegative integer scalar, unit count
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
out = ricemath_sht_call('equal_area_rings', n_side);
end
