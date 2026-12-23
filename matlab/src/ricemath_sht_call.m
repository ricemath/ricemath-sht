function varargout = ricemath_sht_call(name, varargin)
    % RICEMATH_SHT_CALL Calls one function of the C library through the MEX gateway.
    %
    %   out = ricemath_sht_call(name, arg1, arg2, ...)
    %
    %   Inputs:
    %     name: character vector, the Rust name of the function.
    %     arg1, arg2, ...: real double or single arrays; a scalar is broadcast.
    %
    %   Outputs:
    %     out: the result array, or a struct with the C field names.
    %
    %   Errors:
    %     ricemath:sht:<kind> with the C detail text. The gateway raises them.
    %
    %   This is a plain function on the path: Octave does not find private functions of a
    %   namespace folder. Every numeric result comes from the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    count = max(nargout, 1);
    varargout = cell(1, count);
    [varargout{1:count}] = ricemath_sht_mex(name, varargin{:});
end
