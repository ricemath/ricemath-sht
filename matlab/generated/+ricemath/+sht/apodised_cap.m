function out = apodised_cap(theta, radius, width)
%APODISED_CAP Returns the value of the apodised cap mask at the colatitude `theta`.
%
%   out = ricemath.sht.apodised_cap(theta, radius, width)
%
%   Inputs:
%     theta: real array, unit radians
%     radius: real array, unit sample units
%     width: real array, unit sample units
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
out = ricemath_sht_call('apodised_cap', theta, radius, width);
end
