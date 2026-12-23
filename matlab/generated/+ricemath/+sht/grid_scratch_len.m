function out = grid_scratch_len(grid_kind, grid_count, grid_longitudes, top)
%GRID_SCRATCH_LEN Returns the required real-transform scratch length in real elements.
%
%   out = ricemath.sht.grid_scratch_len(grid_kind, grid_count, grid_longitudes, top)
%
%   Inputs:
%     grid_kind: integer array, unit count
%     grid_count: nonnegative integer array, unit count
%     grid_longitudes: nonnegative integer array, unit count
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
out = ricemath_sht_call('grid_scratch_len', grid_kind, grid_count, grid_longitudes, top);
end
