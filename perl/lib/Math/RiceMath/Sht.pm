package Math::RiceMath::Sht;

use strict;
use warnings;
use Exporter 'import';

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Sht - Perl binding of the RiceMath spherical harmonic transform library

=head1 SYNOPSIS

    use Math::RiceMath::Sht;

=head1 DESCRIPTION

This module binds the C library of the ricemath-sht-capi crate with FFI::Platypus.
Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
