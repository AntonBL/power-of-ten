function processData(input: string): string {
    const trimmed = input.trim();
    const lower = trimmed.toLowerCase();
    const replaced = lower.replace("a", "b");
    const split = replaced.split(",");
    return split.join("-");
}
