function varargout = ricemath_sht_call(name, varargin)
    % RICEMATH_SHT_CALL Calls one function of the C library through the MEX gateway.
    %
    %   out = ricemath_sht_call(name, arg1, arg2, ...)
    %   [out, err] = ricemath_sht_call(name, arg1, arg2, ...)
    %
    %   Inputs:
    %     name: character vector, the Rust name of the function.
    %     arg1, arg2, ...: real double or single arrays; a scalar is broadcast.
    %
    %   Outputs:
    %     out: the result array, or a struct with the C field names. It is [] when the
    %          C library gives a status.
    %     err: the extra last output. It is [] on success. After a C status it is a
    %          struct with status (the C status number), kind_name (invalid, length,
    %          overflow, null or internal), message, and the set fields of the detail
    %          (argument and reason).
    %
    %   Errors:
    %     Without the extra output: ricemath:sht:<kind name> with the C detail text, in the
    %     form "argument: reason". With the extra output a C status never throws.
    %     A wrong count of arguments still throws, as it is no C status.
    %
    %   The extra output is the output after the last result of the C function. A function
    %   with two results has [a, b] without the status and [a, b, err] with it.
    %
    %   This is a plain function on the path: Octave does not find private functions of a
    %   namespace folder. Every numeric result comes from the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    count = max(nargout, 1);
    varargout = cell(1, count);
    try
        [varargout{1:count}] = ricemath_sht_mex(name, varargin{:});
    catch caught
        if count < 2 || ~is_count_error(caught)
            rethrow(caught);
        end
        varargout = call_with_status(name, varargin, count);
    end
end

function result = is_count_error(caught)
    % True when the gateway says that the function has fewer results than asked.
    % The text is "<name> gives one result" or "<name> gives <n> results".
    pattern = ' gives (one result|\d+ results)$';
    found = regexp(caught.message, pattern, 'once');
    result = strcmp(caught.identifier, 'ricemath:sht:invalid') && ~isempty(found);
end

function out = call_with_status(name, args, count)
    % Calls with one output less and returns the results and the status struct.
    out = cell(1, count);
    results = cell(1, count - 1);
    try
        [results{:}] = ricemath_sht_mex(name, args{:});
        out(1:count - 1) = results;
        out{count} = [];
    catch caught
        out{count} = status_struct(caught);
        out(1:count - 1) = {[]};
    end
end

function err = status_struct(caught)
    % Builds the struct of a C status from the error of the gateway.
    kinds = {'invalid', 'length', 'overflow', 'null', 'internal'};
    prefix = 'ricemath:sht:';
    if ~strncmp(caught.identifier, prefix, numel(prefix))
        rethrow(caught);
    end
    kind_name = caught.identifier(numel(prefix) + 1:end);
    err.status = find(strcmp(kinds, kind_name));
    if isempty(err.status)
        err.status = numel(kinds);
        kind_name = 'internal';
    end
    err.kind_name = kind_name;
    % Octave puts the name of the MEX file before the text of the gateway.
    text = regexprep(caught.message, '^ricemath_sht_mex: ', '');
    err.message = text;
    split = strfind(text, ': ');
    if ~isempty(split)
        err.argument = text(1:split(1) - 1);
        err.reason = text(split(1) + 2:end);
    end
end
