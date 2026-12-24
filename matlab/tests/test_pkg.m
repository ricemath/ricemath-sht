function test_pkg()
    % TEST_PKG Octave test that builds the package, installs it and calls it.
    %
    %   test('test_pkg') runs the %!test block below. build_pkg writes into a temporary
    %   folder. pkg install uses a temporary prefix and list file, so the Octave
    %   installation and the source tree stay unchanged.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_pkg'))));
%!endfunction
%!function remove_all(folders)
%!  for k = 1:numel(folders)
%!    if exist(folders{k}, 'dir')
%!      confirm_recursive_rmdir(false, 'local');
%!      rmdir(folders{k}, 's');
%!    end
%!  end
%!endfunction

%!function cleanup(work, old_dir, old_path, old_prefix)
%!  cd(old_dir);
%!  path(old_path);
%!  pkg('prefix', old_prefix, old_prefix);
%!  remove_all({work});
%!endfunction

%!test
%! root = repo_root();
%! mex_file = which('ricemath_sht_mex');
%! assert(~isempty(mex_file), 'the MEX file is not on the path');
%! work = tempname();
%! mkdir(work);
%! old_path = path();
%! old_prefix = pkg('prefix');
%! cleaner = onCleanup(@() cleanup(work, pwd(), old_path, old_prefix));
%! before = dir(fullfile(root, 'matlab'));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! tarball = build_pkg(work, mex_file);
%! assert(exist(tarball, 'file') == 2);
%! prefix = fullfile(work, 'prefix');
%! mkdir(prefix);
%! list = fullfile(work, 'octave_packages');
%! pkg('prefix', prefix, prefix);
%! pkg('local_list', list);
%! rmpath(fileparts(which('ricemath_sht_call')));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-sht');
%! assert(ricemath.sht.coefficient_index(3, 2, 1), 5);
%! pkg('uninstall', 'ricemath-sht');
%! after = dir(fullfile(root, 'matlab'));
%! assert({before.name}, {after.name});
%! assert(isempty(dir(fullfile(root, '*.tar.gz'))));
