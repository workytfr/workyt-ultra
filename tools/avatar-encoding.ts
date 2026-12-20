// QuickJS ne contient pas les API du navigateur. Blobatar utilise TextEncoder
// pour transformer la graine et les noms de ses paramètres en octets UTF-8.
globalThis.TextEncoder ??= class {
    encode(text: string) {
        const bytes = encodeURIComponent(text).replace(/%([0-9A-F]{2})/g, (_, hex) =>
            String.fromCharCode(parseInt(hex, 16))
        );
        return Uint8Array.from(bytes, c => c.charCodeAt(0));
    }
} as typeof TextEncoder;
