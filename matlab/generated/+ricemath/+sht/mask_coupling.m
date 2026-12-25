function out = mask_coupling(w, top)
%MASK_COUPLING Writes the mode-coupling matrix of a mask power spectrum `w`, row by row.
%
%   out = ricemath.sht.mask_coupling(w, top)
%
%   Inputs:
%     w: real vector (may be empty), unit sample units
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
out = ricemath_sht_call('mask_coupling', w, top);
end
