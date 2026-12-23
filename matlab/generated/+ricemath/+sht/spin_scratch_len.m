function out = spin_scratch_len(top)
%SPIN_SCRATCH_LEN Returns 5 * top + 3 scratch elements. Overflow returns status 3.
%
%   out = ricemath.sht.spin_scratch_len(top)
%
%   Inputs:
%     top: nonnegative integer array, unit count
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
out = ricemath_sht_call('spin_scratch_len', top);
end
