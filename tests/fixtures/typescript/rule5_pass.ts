function validate(data: unknown): void {
    console.assert(typeof data === "object", "must be object");
    console.assert(data !== null, "must not be null");
    process(data);
}
