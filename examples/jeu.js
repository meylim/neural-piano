// Run from the console of a local Studio page after enabling audio.
async function playThird(){
 await sound().resume();
 press(60,72);press(64,68);
 await new Promise(resolve=>setTimeout(resolve,750));
 release(60);release(64)
}
playThird();

