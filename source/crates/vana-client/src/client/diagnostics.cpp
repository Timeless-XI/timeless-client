// Runs only in a short-lived helper. Never enumerate accounts, processes, display
// paths, EDIDs or hardware serials. Bound output so the parent can wait before reading.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <dxgi1_6.h>
#include <cstdio>
#include <string>
#include <cstdint>

static std::string model(const wchar_t* src) {
    std::string out;
    for (; *src && out.size()<72; ++src) {
        wchar_t c=*src;
        if ((c>=L'A' && c<=L'Z') || (c>=L'a' && c<=L'z') || (c>=L'0' && c<=L'9') ||
            wcschr(L"().+-",c)) out.push_back(static_cast<char>(c));
        else if (!out.empty() && out.back()!=' ') out.push_back(' ');
    }
    if (!out.empty() && out.back()==' ') out.pop_back();
    return out.empty() ? "Unknown" : out;
}

extern "C" void tx_inventory() {
    const wchar_t* os=L"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    DWORD build=0, rev=0, bytes=sizeof(DWORD);
    wchar_t number[16]={}, cpu[128]={};
    DWORD n=sizeof(number);
    if (!RegGetValueW(HKEY_LOCAL_MACHINE,os,L"CurrentBuildNumber",RRF_RT_REG_SZ,nullptr,number,&n))
        build=wcstoul(number,nullptr,10);
    RegGetValueW(HKEY_LOCAL_MACHINE,os,L"UBR",RRF_RT_REG_DWORD,nullptr,&rev,&bytes);
    n=sizeof(cpu);
    if (RegGetValueW(HKEY_LOCAL_MACHINE,L"HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0",
                     L"ProcessorNameString",RRF_RT_REG_SZ,nullptr,cpu,&n)) cpu[0]=0;
    MEMORYSTATUSEX ram={};
    ram.dwLength=sizeof(ram);
    GlobalMemoryStatusEx(&ram);
    printf("Windows build %lu.%lu | CPU %s | threads %lu | RAM %llu MiB free of %llu\n",
           build,rev,model(cpu).c_str(),GetActiveProcessorCount(ALL_PROCESSOR_GROUPS),
           ram.ullAvailPhys>>20,ram.ullTotalPhys>>20);
    fflush(stdout);
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    IDXGIFactory1* factory=nullptr;
    if (FAILED(CreateDXGIFactory1(IID_PPV_ARGS(&factory)))) return;
    unsigned screens=0;
    for (unsigned i=0;i<8;++i) {
        IDXGIAdapter1* a=nullptr;
        if (FAILED(factory->EnumAdapters1(i,&a))) break;
        DXGI_ADAPTER_DESC1 desc={};
        if (FAILED(a->GetDesc1(&desc)) || (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE)) {
            a->Release();
            continue;
        }
        LARGE_INTEGER ver={};
        char driver[40]="unknown",budget[60]="unknown";
        if (SUCCEEDED(a->CheckInterfaceSupport(__uuidof(IDXGIDevice),&ver)))
            snprintf(driver,sizeof(driver),"%u.%u.%u.%u",HIWORD(ver.HighPart),LOWORD(ver.HighPart),
                     HIWORD(ver.LowPart),LOWORD(ver.LowPart));
        IDXGIAdapter3* a3=nullptr;
        if (SUCCEEDED(a->QueryInterface(IID_PPV_ARGS(&a3)))) {
            DXGI_QUERY_VIDEO_MEMORY_INFO m={};
            if (SUCCEEDED(a3->QueryVideoMemoryInfo(0,DXGI_MEMORY_SEGMENT_GROUP_LOCAL,&m)))
                snprintf(budget,sizeof(budget),"%llu MiB of %llu", (m.Budget>m.CurrentUsage ? m.Budget-m.CurrentUsage : 0)>>20,m.Budget>>20);
            a3->Release();
        }
        printf("GPU %04x:%04x | %s | driver %s | dedicated %llu MiB | local budget left %s\n",
               desc.VendorId,desc.DeviceId,model(desc.Description).c_str(),driver,
               static_cast<unsigned long long>(desc.DedicatedVideoMemory)>>20,budget);
        for (unsigned j=0;screens<8;++j) {
            IDXGIOutput* output=nullptr;
            if (FAILED(a->EnumOutputs(j,&output))) break;
            DXGI_OUTPUT_DESC d={};
            DEVMODEW mode={};
            mode.dmSize=sizeof(mode);
            if (SUCCEEDED(output->GetDesc(&d)) && d.AttachedToDesktop &&
                EnumDisplaySettingsW(d.DeviceName,ENUM_CURRENT_SETTINGS,&mode)) {
                UINT dpi=0,y=0;
                HMODULE lib=LoadLibraryExW(L"shcore.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32);
                if (lib) {
                    using ReadDpi=HRESULT(WINAPI*)(HMONITOR,int,UINT*,UINT*);
                    auto read=reinterpret_cast<ReadDpi>(GetProcAddress(lib,"GetDpiForMonitor"));
                    if (read && FAILED(read(d.Monitor,0,&dpi,&y))) dpi=0;
                    FreeLibrary(lib);
                }
                const char* hdr="unknown";
                IDXGIOutput6* out6=nullptr;
                if (SUCCEEDED(output->QueryInterface(IID_PPV_ARGS(&out6)))) {
                    DXGI_OUTPUT_DESC1 ext={};
                    if (SUCCEEDED(out6->GetDesc1(&ext)))
                        hdr=ext.ColorSpace==DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020 ? "on" : "off";
                    out6->Release();
                }
                printf("Display %u | %lux%lu | %lu Hz | scale %u%% | HDR %s\n",
                       ++screens,mode.dmPelsWidth,mode.dmPelsHeight,mode.dmDisplayFrequency,(dpi*100+48)/96,hdr);
            }
            output->Release();
        }
        a->Release();
    }
    factory->Release();
}

// Release builds often have no symbols on the player's PC. Capture image-relative
// offsets for staff symbolication using the matching build, never absolute addresses.
extern "C" unsigned tx_frames(unsigned* out) {
    void* frames[32]={};
    const auto count=CaptureStackBackTrace(1,32,frames,nullptr);
    auto base=GetModuleHandleW(nullptr);
    unsigned n=0;
    for (unsigned i=0;i<count;++i) {
        MEMORY_BASIC_INFORMATION region={};
        if (VirtualQuery(frames[i],&region,sizeof(region)) && region.AllocationBase==base)
            out[n++]=static_cast<unsigned>(reinterpret_cast<uintptr_t>(frames[i])-reinterpret_cast<uintptr_t>(base));
    }
    return n;
}
