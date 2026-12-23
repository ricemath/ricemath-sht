function failures = run_tests()
    % RUN_TESTS Runs the %!test blocks of every matlab/tests/test_*.m file.
    %
    %   failures = run_tests()
    %
    %   Outputs:
    %     failures: number of failed test blocks. Use exit(run_tests()) in a script.
    %
    %   Errors: none. A test file that raises an error counts as one failure.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + (total - passed);
        if total == 0
            failures = failures + 1;
        end
    end
end
