function out = decouple_work_len(n)
%DECOUPLE_WORK_LEN Returns the double-precision work length of rm_sht_decouple.
%
%   out = ricemath.sht.decouple_work_len(n)
%
%   Inputs:
%     n: nonnegative integer array, unit count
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
out = ricemath_sht_call('decouple_work_len', n);
end
