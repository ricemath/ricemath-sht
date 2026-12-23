function out = coefficient_index(top, l, m)
%COEFFICIENT_INDEX Returns the index in order-first triangular storage. Orders are nonnegative.
%
%   out = ricemath.sht.coefficient_index(top, l, m)
%
%   Inputs:
%     top: nonnegative integer array, unit count
%     l: nonnegative integer array, unit count
%     m: nonnegative integer array, unit count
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
out = ricemath_sht_call('coefficient_index', top, l, m);
end
