function poller(): void {
    console.assert(true, "ok");
    console.assert(true, "ok");
    while (true) {
        const data = fetch_data();
        if (!data) break;
    }
}
