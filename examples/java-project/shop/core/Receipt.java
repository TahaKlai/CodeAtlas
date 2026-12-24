package shop.core;

// Intentional cycle for the architecture review exercise.
final class Receipt {
    Refund refund;
}

final class Refund {
    Receipt original;
}
