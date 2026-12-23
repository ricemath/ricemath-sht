function [out, uncertainty, noise_bias] = power_spectrum_u(coefficients, std_dev, top)
%POWER_SPECTRUM_U Writes power, standard uncertainty, and additive noise bias.
%
%   [out, uncertainty, noise_bias] = ricemath.sht.power_spectrum_u(coefficients, std_dev, top)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: column vector
%     uncertainty: column vector
%     noise_bias: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, uncertainty, noise_bias] = ricemath_sht_call('power_spectrum_u', coefficients, std_dev, top);
end
