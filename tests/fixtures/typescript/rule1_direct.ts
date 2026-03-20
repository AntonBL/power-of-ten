function countdown(n: number): void {
    console.assert(n >= 0, "must be non-negative");
    console.assert(Number.isInteger(n), "must be integer");
    if (n <= 0) return;
    console.log(n);
    countdown(n - 1);
}
