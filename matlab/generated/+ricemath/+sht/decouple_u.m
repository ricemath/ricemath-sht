function [out, uncertainty] = decouple_u(k, n, c, std_dev)
%DECOUPLE_U Like rm_sht_decouple, with the exact standard deviation of the result.
%
%   [out, uncertainty] = ricemath.sht.decouple_u(k, n, c, std_dev)
%
%   Inputs:
%     k: real vector (may be empty), unit sample units
%     n: nonnegative integer scalar, unit count
%     c: real vector (may be empty), unit sample units
%     std_dev: real vector (may be empty), unit sample units
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: column vector
%     uncertainty: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, uncertainty] = ricemath_sht_call('decouple_u', k, n, c, std_dev);
end
