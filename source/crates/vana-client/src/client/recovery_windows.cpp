#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <initializer_list>

extern "C" int tx_graphics_tick(void*,int,wchar_t*);
extern "C" int tx_crash(void*,int,wchar_t*);
static INT_PTR CALLBACK crashProc(HWND d,UINT msg,WPARAM wp,LPARAM lp) {
    wchar_t text[12289]={};
    if(msg==WM_INITDIALOG) {
        SetWindowLongPtrW(d,DWLP_USER,lp);
        tx_crash(reinterpret_cast<void*>(lp),0,text);
        EnableWindow(GetDlgItem(d,IDOK),FALSE);
        SetDlgItemTextW(d,201,L"Reading hardware and recent crash evidence...");
        if(!SetTimer(d,66,100,nullptr)) EndDialog(d,0);
        return TRUE;
    }
    void* state=reinterpret_cast<void*>(GetWindowLongPtrW(d,DWLP_USER));
    if(!state) return FALSE;
    if(msg==WM_CLOSE || (msg==WM_COMMAND && LOWORD(wp)==IDCANCEL)) {
        if(IsWindowEnabled(GetDlgItem(d,IDCANCEL))) EndDialog(d,0);
        return TRUE;
    }
    if(msg==WM_TIMER && wp==66) {
        int rc=tx_crash(state,3,text);
        if(rc!=-1) {
            KillTimer(d,66);
            SetDlgItemTextW(d,201,text);
            EnableWindow(GetDlgItem(d,IDOK),rc==0);
        }
        return TRUE;
    }
    bool send=msg==WM_COMMAND && LOWORD(wp)==IDOK && IsWindowEnabled(GetDlgItem(d,IDOK));
    if(send || (msg==WM_TIMER && wp==65)) {
        if(send) {
            if(!SetTimer(d,65,150,nullptr)) return TRUE;
            EnableWindow(GetDlgItem(d,IDOK),FALSE);
            EnableWindow(GetDlgItem(d,IDCANCEL),FALSE);
            SetDlgItemTextW(d,202,L"Sending to staff...");
        }
        int rc=tx_crash(state,send?1:2,text);
        if(rc>=0) {
            KillTimer(d,65);
            SetDlgItemTextW(d,202,text);
            EnableWindow(GetDlgItem(d,IDCANCEL),TRUE);
            SetFocus(GetDlgItem(d,IDCANCEL));
            SetDlgItemTextW(d,IDCANCEL,L"Done");
            if(rc==1) EnableWindow(GetDlgItem(GetParent(d),111),FALSE);
        }
        return TRUE;
    }
    return FALSE;
}
struct LaunchHelp {
    void *check;
    int saved;
    bool testing;
    const wchar_t *summary;
    int suggested;
    bool manual;
    int test; // A nonzero value is only supplied by the native dialog tests.
    bool reporting;
    bool checked;
};
static INT_PTR CALLBACK launchHelpProc(HWND dialog, UINT message, WPARAM wp, LPARAM lp) {
    if(message == WM_INITDIALOG) {
        auto& data=*reinterpret_cast<LaunchHelp*>(lp);
        SetWindowLongPtrW(dialog,DWLP_USER,lp);
        if(data.manual) SetDlgItemTextW(dialog,101,L"Choose how to start Timeless XI.");
        if(data.saved>0) SetDlgItemTextW(dialog,101,data.saved==1?L"Compatibility Mode is on (DirectX 12).":L"Compatibility Mode is on (Vulkan).");
        if(data.saved<0) {
            EnableWindow(GetDlgItem(dialog,107),FALSE);
            SetDlgItemTextW(dialog,101,L"Cannot save settings. Close other copies or check folder access.");
        }
        SetDlgItemTextW(dialog,103,data.summary);
        SendDlgItemMessageW(dialog,102,CB_ADDSTRING,0,reinterpret_cast<LPARAM>(L"DirectX 12"));
        SendDlgItemMessageW(dialog,102,CB_ADDSTRING,0,reinterpret_cast<LPARAM>(L"Vulkan"));
        SendDlgItemMessageW(dialog,102,CB_SETCURSEL,data.suggested,0);
        if(data.test) {
            if(!GetDlgItem(dialog,103) || !GetDlgItem(dialog,104) || !GetDlgItem(dialog,105) ||
               SendDlgItemMessageW(dialog,102,CB_GETCOUNT,0,0)!=2) EndDialog(dialog,-1);
            else SendMessageW(dialog,WM_COMMAND,data.test,0);
            return TRUE;
        }
        SetFocus(GetDlgItem(dialog,IDOK));
        return FALSE;
    }
    auto* data=reinterpret_cast<LaunchHelp*>(GetWindowLongPtrW(dialog,DWLP_USER));
    if(!data) return FALSE;
    if(message==WM_TIMER && wp==64 && data->testing) {
        wchar_t buf[2048]={};
        int result=tx_graphics_tick(data->check,0,buf);
        if(buf[0]) {
            SetDlgItemTextW(dialog,103,buf);
            SendDlgItemMessageW(dialog,103,EM_LINESCROLL,0,100);
        }
        if(result>=0) {
            KillTimer(dialog,64);
            data->testing=false;
            for(int id: {1,102,104,106,107,111}) EnableWindow(GetDlgItem(dialog,id),id!=107 || data->saved>=0);
            SetDlgItemTextW(dialog,108,L"&Test graphics");
            if(result>0) SendDlgItemMessageW(dialog,102,CB_SETCURSEL,result-1,0);
            data->checked=true;
            SetDlgItemTextW(dialog,109,result>0?L"Passing option selected. Choose Compatibility Mode to keep it. Choose Report a Crash to share results.":L"No passing baseline. Choose Report a Crash to review the results.");
            if(data->reporting) PostMessageW(dialog,WM_COMMAND,111,0);
        }
        return TRUE;
    }
    if(message == WM_CLOSE) {EndDialog(dialog,0);return TRUE;}
    if(message != WM_COMMAND) return FALSE;
    if(data->testing && LOWORD(wp)!=108 && LOWORD(wp)!=IDCANCEL) return TRUE;
    switch(LOWORD(wp)) {
        case 111:
            if(!data->checked) {
                data->reporting=true;
                SendMessageW(dialog,WM_COMMAND,108,0);
                return TRUE;
            }
            data->reporting=false;
            DialogBoxParamW(GetModuleHandleW(nullptr),MAKEINTRESOURCEW(813),dialog,crashProc,reinterpret_cast<LPARAM>(data->check));
            return TRUE;
        case 107: EndDialog(dialog,SendDlgItemMessageW(dialog,102,CB_GETCURSEL,0,0)==1?5:4);return TRUE;
        case 108: {
            if(data->testing) {
                tx_graphics_tick(data->check,2,nullptr);
                KillTimer(dialog,64);
                data->testing=false;
                for(int id: {1,102,104,106,107,111}) EnableWindow(GetDlgItem(dialog,id),id!=107 || data->saved>=0);
                SetDlgItemTextW(dialog,108,L"&Test graphics");
                SetDlgItemTextW(dialog,109,L"Test canceled. No settings changed.");
                data->checked=true;
                if(data->reporting) PostMessageW(dialog,WM_COMMAND,111,0);
            } else if(SetTimer(dialog,64,100,nullptr)) {
                data->testing=true;
                data->checked=false;
                for(int id: {1,102,104,106,107,111}) EnableWindow(GetDlgItem(dialog,id),FALSE);
                SetDlgItemTextW(dialog,108,L"Stop &test");
                SetDlgItemTextW(dialog,104,L"&Copy details");
                SetDlgItemTextW(dialog,109,data->reporting?L"Checking graphics. Full Screen may flash briefly. Nothing sent yet.":L"Checking graphics. Full Screen may flash briefly. You can stop at any time.");
                tx_graphics_tick(data->check,1,nullptr);
            }
            return TRUE;
        }
        case IDCANCEL: EndDialog(dialog,0);return TRUE;
        case 106: EndDialog(dialog,1);return TRUE;
        case IDOK: EndDialog(dialog,SendDlgItemMessageW(dialog,102,CB_GETCURSEL,0,0)==1?3:2);return TRUE;
        case 104: {
            HWND edit=GetDlgItem(dialog,103);
            SendMessageW(edit,EM_SETSEL,0,-1);
            SetFocus(edit);
            const DWORD seq=GetClipboardSequenceNumber();
            SendMessageW(edit,WM_COPY,0,0);
            SetDlgItemTextW(dialog,104,seq==GetClipboardSequenceNumber()?L"Try copy again":L"Copied");
            return TRUE;
        }
        case 110: tx_graphics_tick(data->check,3,nullptr);return TRUE;
        case 105:
            if(reinterpret_cast<INT_PTR>(ShellExecuteW(dialog,L"open",L"https://timelessxi.gg/discord/",nullptr,nullptr,SW_SHOWNORMAL))<=32)
                MessageBoxW(dialog,L"Visit timelessxi.gg/discord/ and open #tickets.",L"Timeless XI",MB_OK);
            return TRUE;
        default: return FALSE;
    }
}
extern "C" int tx_launch_help(const wchar_t* summary,int vulkan,int manual,int test,void* check,int saved) {
    LaunchHelp data={check,saved,false,summary,vulkan,manual!=0,test,false,false};
    int result=static_cast<int>(DialogBoxParamW(GetModuleHandleW(nullptr),MAKEINTRESOURCEW(812),nullptr,
                                               launchHelpProc,reinterpret_cast<LPARAM>(&data)));
    if(result<0 && !test){
        result=MessageBoxW(nullptr,L"Start Timeless XI once in safe mode? Choose No for a normal start.",
                          L"Timeless XI",MB_YESNOCANCEL|MB_ICONWARNING);
        return result==IDYES?2:result==IDNO?1:0;
    }
    return result;
}
