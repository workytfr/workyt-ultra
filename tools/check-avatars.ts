import { renderAvatarSvg, AVATAR_ACCESSORIES } from "../../workytapp/lib/avatarLook";
import { FOXY_TO_SKIN } from "../../workytapp/lib/foxySkins";
import vm from "node:vm";
import {strict as assert} from "node:assert";
const ctx = {} as { workytAvatar(seed:string, look:string, filename:string): [string,boolean] };
vm.runInNewContext(await Bun.file("assets/avatar.js").text(),ctx);
let checked=0;
function compare(seed: string, look: Record<string, string>, filename="") {
  let skin=FOXY_TO_SKIN[filename];
  const wanted=renderAvatarSvg(seed,skin?{...look,skin}:look).replace(/<style>[\s\S]*?<\/style>/g,"");
  const [svg, legacy]=ctx.workytAvatar(seed,JSON.stringify(look),filename);
  assert.equal(legacy,Boolean(skin));
  assert.equal(svg,wanted);
  checked++;
}
for(const seed of ["0123456789abcdef01234567","fedcba9876543210fedcba98","112233445566778899aabbcc"]) {
  compare(seed,{});
  for (const {id, slot} of AVATAR_ACCESSORIES) compare(seed,{[slot]:id});
  for (const file of Object.keys(FOXY_TO_SKIN)) compare(seed,{},file);
}
console.log("Avatars identiques au module mobile",checked, "dont", AVATAR_ACCESSORIES.length,"accessoires sur 3 profils.");
