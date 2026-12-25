function out = apodised_cap_work_len(top)
%APODISED_CAP_WORK_LEN Returns the double-precision work length of rm_sht_apodised_cap_spectrum.
%
%   out = ricemath.sht.apodised_cap_work_len(top)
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
out = ricemath_sht_call('apodised_cap_work_len', top);
end
