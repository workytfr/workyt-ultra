// Régénération depuis la racine, avec workytapp et ses dépendances à côté.
// bun build tools/avatar.ts --format=iife --minify --outfile=assets/avatar.js
// Le moteur n'exécute que ce module embarqué. Les données du site restent du JSON.
import "./avatar-encoding";
import { renderAvatarSvg, sanitizeLook } from "../../workytapp/lib/avatarLook";
import { skinForFoxy } from "../../workytapp/lib/foxySkins";

(globalThis as any).workytAvatar = (seed: string, rawLook: string, filename: string) => {
    const look = sanitizeLook(JSON.parse(rawLook));
    const skin = skinForFoxy(filename);
    if (skin && !look.skin) look.skin = skin;
    return [
        renderAvatarSvg(seed, look).replace(/<style>[\s\S]*?<\/style>/g, ""),
        Boolean(skin),
    ];
};
