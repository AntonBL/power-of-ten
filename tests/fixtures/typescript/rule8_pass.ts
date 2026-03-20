function safe(): void {
    console.assert(true, "ok");
    console.assert(true, "ok");
    const result = 1 + 2;
    console.log(result);
}
