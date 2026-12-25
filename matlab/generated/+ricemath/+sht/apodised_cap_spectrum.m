function out = apodised_cap_spectrum(radius, width, top)
%APODISED_CAP_SPECTRUM Writes the power spectrum of an apodised cap mask.
%
%   out = ricemath.sht.apodised_cap_spectrum(radius, width, top)
%
%   Inputs:
%     radius: real scalar, unit sample units
%     width: real scalar, unit sample units
%     top: nonnegative integer scalar, unit count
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
out = ricemath_sht_call('apodised_cap_spectrum', radius, width, top);
end
