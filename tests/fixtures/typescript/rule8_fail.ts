function dangerous(): void {
    console.assert(true, "ok");
    console.assert(true, "ok");
    const result = eval("1 + 2");
    console.log(result);
}
