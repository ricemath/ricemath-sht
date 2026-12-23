function out = power_spectrum(coefficients, top)
%POWER_SPECTRUM Writes power at each degree. Its unit is the squared coefficient unit.
%
%   out = ricemath.sht.power_spectrum(coefficients, top)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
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
out = ricemath_sht_call('power_spectrum', coefficients, top);
end
