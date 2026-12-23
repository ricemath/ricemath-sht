package Math::RiceMath::Sht::Error;

use strict;
use warnings;
use Carp qw(croak);
use overload
    q{""}    => sub { $_[0]->message },
    'bool'   => sub {1},
    fallback => 1;

our $VERSION = '0.0.0';

# C status code => subclass suffix; the order follows enum rm_sht_status.
my %KIND = (
    1 => 'Invalid',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'Null',
    5 => 'Internal',
);

for my $suffix ( values %KIND, 'LibraryNotFound' ) {
    my $class = "Math::RiceMath::Sht::Error::$suffix";
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- one loop makes the subclasses
    @{"${class}::ISA"} = ('Math::RiceMath::Sht::Error');
}

sub class_for_status {
    my ( $class, $status ) = @_;
    my $suffix = $KIND{$status} // 'Internal';
    return "Math::RiceMath::Sht::Error::$suffix";
}

sub new {
    my ( $class, %field ) = @_;
    return bless {%field}, $class;
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);    ## no critic (RequireCarping) -- the exception is an object
}

for my $name (qw(status kind field reason position)) {
    no strict "refs";           ## no critic (ProhibitNoStrict) -- one loop makes the accessors
    *{$name} = sub { my ($self) = @_; return $self->{$name} };
}

sub numbers   { my ($self) = @_; return $self->{numbers} // {} }
sub kind_name { my ($self) = @_; return ( split /::/x, ref $self )[-1] }

sub message {
    my ($self) = @_;
    my @part = ( $self->kind_name );
    push @part, "field $self->{field}" if defined $self->{field}  && length $self->{field};
    push @part, $self->{reason}        if defined $self->{reason} && length $self->{reason};
    push @part, $self->{message}       if defined $self->{message};
    return join ': ', @part;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sht::Error - exception classes of Math::RiceMath::Sht

=head1 SYNOPSIS

    use Math::RiceMath::Sht qw(legendre_value);
    my $ok = eval { legendre_value( 0, 0, 2.0, [0] ); 1 };
    if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Sht::Error::Invalid') ) {
        print $@->field, q{ }, $@->reason, "\n";
    }

=head1 DESCRIPTION

Each C status that is not zero has one subclass:
Invalid (1), Length (2), Overflow (3), Null (4) and Internal (5).
C<LibraryNotFound> reports a missing C library.
An object stringifies to its message.

=head1 METHODS

=head2 throw

Class method. Makes the object from the named fields and dies with it.

=head2 class_for_status

Class method. Gives the subclass name for a C status code.

=head2 status

The C status code, or undef for C<LibraryNotFound>.

=head2 kind

The kind that the C detail holds.

=head2 kind_name

The last part of the class name.

=head2 field

The name of the argument that the C detail names.

=head2 reason

The reason text of the C detail.

=head2 position

The position of the fault. The C detail has no position, so the value is undef.

=head2 numbers

A hash ref of the number fields that the C detail marks. The C detail has none now, so the hash is empty.

=head2 message

The text that the object gives when used as a string.

=head2 new

Class method. Makes the object without dying.

=head1 LICENSE

MIT OR Apache-2.0

=cut
