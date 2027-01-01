/* Visual Studio x64: cl /W4 /O2 piano.c
   Run beside cx.dll in a trusted directory. Use one thread per instrument. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <math.h>
typedef void (__cdecl *Init)(void);
typedef void (__cdecl *Event)(unsigned char,unsigned char,unsigned char);
typedef const float *(__cdecl *Audio)(size_t);
int main(void){
    HMODULE h = LoadLibraryW(L".\\cx.dll");
    if(!h)return 1;
    Init init = (Init)GetProcAddress(h,"pn_init");
    Event send = (Event)GetProcAddress(h,"pn_event");
    Audio audio = (Audio)GetProcAddress(h,"pn_audio");
    if(!init||!send||!audio)return 2;
    init();send(144,60,90);
    double sum=0;
    for(int k=0;k<375;++k){
        if(k==187)send(128,60,0);
        const float *block=audio(128);
        /* Borrowed stereo floats, consume before next call. */
        for(int i=0;i<256;++i)sum+=(double)block[i]*block[i];
    }
    printf("RMS %.8f\n",sqrt(sum/96000));
    return sum>0?0:3;
}

