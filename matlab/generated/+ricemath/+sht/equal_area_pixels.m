function out = equal_area_pixels(n_side)
%EQUAL_AREA_PIXELS Returns the number of pixels, 12 * n_side squared.
%
%   out = ricemath.sht.equal_area_pixels(n_side)
%
%   Inputs:
%     n_side: nonnegative integer array, unit count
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
out = ricemath_sht_call('equal_area_pixels', n_side);
end
