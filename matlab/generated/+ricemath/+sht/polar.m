function out = polar(value_re, value_im, variance_re, variance_im, variance_covariance)
%POLAR Returns amplitude, phase, and their standard uncertainties. Phase is in radians.
%
%   out = ricemath.sht.polar(value_re, value_im, variance_re, variance_im, variance_covariance)
%
%   Inputs:
%     value_re: real array, unit sample units
%     value_im: real array, unit sample units
%     variance_re: real array, unit sample units
%     variance_im: real array, unit sample units
%     variance_covariance: real array, unit sample units
%   A scalar input is broadcast. The other inputs must share one size.
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: struct with fields amplitude, amplitude_std_dev, phase,
%     phase_std_dev (phase in radians), each an array of the input size.
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('polar', value_re, value_im, variance_re, variance_im, variance_covariance);
end
