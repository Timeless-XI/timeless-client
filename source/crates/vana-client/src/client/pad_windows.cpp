// Poll on a single worker. Keep ownership of DirectInput interfaces on that thread.
#define DIRECTINPUT_VERSION 0x0800
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <dinput.h>
#include <xinput.h>
#include <cstdint>
#include <cstring>
#include <new>

struct Sample {
    GUID guid;
    WCHAR name[260];
    uint8_t buttons[132]; // 128 physical buttons followed by POV right, left, up, down
    float axes[8];
    uint32_t slot; // zero for DirectInput, otherwise 1-based XInput slot
};
struct Reader {
    IDirectInput8W* di = nullptr;
    IDirectInputDevice8W* dev[8] = {};
    DIDEVICEINSTANCEW info[8] = {};
    ULONGLONG scan = 0;
    bool seen[8] = {};
    DWORD slots = 0;
    ~Reader() {
        for (auto d : dev) if (d) { d->Unacquire(); d->Release(); }
        if (di) di->Release();
    }
    static BOOL CALLBACK add(const DIDEVICEINSTANCEW* inst, void* ctx) {
        Reader& r = *static_cast<Reader*>(ctx);
        int freeSlot=-1;
        for(int i=0;i<8;i++) {
            if (!r.dev[i]) { freeSlot=i; continue; }
            if (IsEqualGUID(inst->guidInstance,r.info[i].guidInstance)) {
                r.seen[i]=true; return DIENUM_CONTINUE;
            }
        }
        if (freeSlot<0) return DIENUM_CONTINUE;
        IDirectInputDevice8W* d=nullptr;
        if (FAILED(r.di->CreateDevice(inst->guidInstance,&d,nullptr))) return DIENUM_CONTINUE;
        DIPROPGUIDANDPATH path = {};
        path.diph.dwSize=sizeof(path); path.diph.dwHeaderSize=sizeof(DIPROPHEADER);
        // Xbox devices have a second, lossy DirectInput projection. Never merge the two streams.
        if ((SUCCEEDED(d->GetProperty(DIPROP_GUIDANDPATH,&path.diph)) &&
             (wcsstr(path.wszPath,L"IG_") || wcsstr(path.wszPath,L"ig_"))) ||
             FAILED(d->SetDataFormat(&c_dfDIJoystick2)) ||
             FAILED(d->SetCooperativeLevel(GetDesktopWindow(),DISCL_NONEXCLUSIVE|DISCL_BACKGROUND))) {
            d->Release(); return DIENUM_CONTINUE;
        }
        DIPROPRANGE range={};
        range.diph.dwSize=sizeof(range); range.diph.dwHeaderSize=sizeof(DIPROPHEADER);
        range.diph.dwHow=DIPH_DEVICE; range.lMin=0; range.lMax=65535;
        d->SetProperty(DIPROP_RANGE,&range.diph);
        r.dev[freeSlot]=d; r.info[freeSlot]=*inst; r.seen[freeSlot]=true;
        return DIENUM_CONTINUE;
    }
};
extern "C" Reader* tx_pad_open() {
    auto r=new(std::nothrow) Reader();
    if(r) DirectInput8Create(GetModuleHandleW(nullptr),DIRECTINPUT_VERSION,IID_IDirectInput8W,
                           reinterpret_cast<void**>(&r->di),nullptr);
    return r;
}
extern "C" void tx_pad_close(Reader* r) { delete r; }
extern "C" int tx_pad_read(Reader* r, Sample* out) {
    if (!r) return 0;
    auto now=GetTickCount64();
    bool refresh=now>=r->scan;
    if(refresh) {
        r->scan=now+2500;
        memset(r->seen,0,sizeof(r->seen));
        if(r->di && SUCCEEDED(r->di->EnumDevices(DI8DEVCLASS_GAMECTRL,Reader::add,r,DIEDFL_ATTACHEDONLY))) {
            for(int i=0;i<8;i++) if(r->dev[i] && !r->seen[i]) {
                r->dev[i]->Unacquire(); r->dev[i]->Release(); r->dev[i]=nullptr;
            }
        }
    }
    int n=0;
    for(int i=0;i<8;i++) if(auto d=r->dev[i]) {
        DIJOYSTATE2 js={};
        if (FAILED(d->Poll())) { if(FAILED(d->Acquire())) continue; d->Poll(); }
        if (FAILED(d->GetDeviceState(sizeof(js),&js))) { d->Acquire(); continue; }
        auto& a=out[n++]; a={}; a.guid=r->info[i].guidInstance;
        memcpy(a.name,r->info[i].tszProductName,sizeof(a.name));
        for(int j=0;j<128;j++) a.buttons[j]=js.rgbButtons[j]>>7;
        DWORD hat=js.rgdwPOV[0];
        if(LOWORD(hat)!=0xffff && hat<36000) {
            int h=((hat+2250)/4500)%8;
            a.buttons[128]=h>=1&&h<=3; a.buttons[129]=h>=5&&h<=7;
            a.buttons[130]=h==7||h<=1; a.buttons[131]=h>=3&&h<=5;
        }
        LONG v[]={js.lX,js.lY,js.lZ,js.lRx,js.lRy,js.lRz,js.rglSlider[0],js.rglSlider[1]};
        for(int j=0;j<8;j++) a.axes[j]=v[j]/32767.5f-1.f;
    }
    for(DWORD i=0;i<4;i++) {
        if(!refresh && !(r->slots&(1u<<i))) continue;
        XINPUT_STATE s={};
        if(XInputGetState(i,&s)!=ERROR_SUCCESS) {r->slots&=~(1u<<i);continue;}
        r->slots|=1u<<i;
        auto& a=out[n++]; a={}; a.slot=i+1;
        auto& g=s.Gamepad;
        const WORD mask[]={XINPUT_GAMEPAD_B,XINPUT_GAMEPAD_X,XINPUT_GAMEPAD_Y,XINPUT_GAMEPAD_A,
          XINPUT_GAMEPAD_DPAD_RIGHT,XINPUT_GAMEPAD_DPAD_LEFT,XINPUT_GAMEPAD_DPAD_UP,XINPUT_GAMEPAD_DPAD_DOWN,
          XINPUT_GAMEPAD_LEFT_SHOULDER,0,XINPUT_GAMEPAD_LEFT_THUMB,XINPUT_GAMEPAD_RIGHT_SHOULDER,0,
          XINPUT_GAMEPAD_RIGHT_THUMB,XINPUT_GAMEPAD_START,XINPUT_GAMEPAD_BACK};
        for(int j=0;j<16;j++) a.buttons[j]=(g.wButtons&mask[j])!=0;
        a.axes[0]=g.sThumbLX/32768.f; a.axes[1]=g.sThumbLY/32768.f;
        a.axes[2]=g.sThumbRX/32768.f; a.axes[3]=g.sThumbRY/32768.f;
        a.axes[4]=g.bLeftTrigger/255.f; a.axes[5]=g.bRightTrigger/255.f;
    }
    return n;
}
