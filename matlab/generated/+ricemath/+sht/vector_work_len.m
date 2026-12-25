function out = vector_work_len(top, n_side)
%VECTOR_WORK_LEN Returns the complex work length of the vector functions.
%
%   out = ricemath.sht.vector_work_len(top, n_side)
%
%   Inputs:
%     top: nonnegative integer array, unit count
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
out = ricemath_sht_call('vector_work_len', top, n_side);
end
