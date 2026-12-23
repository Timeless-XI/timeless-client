#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>

struct LaunchHelp {
    const wchar_t *summary;
    int suggested;
    bool manual;
    int test; // A nonzero value is only supplied by the native dialog tests.
};
static INT_PTR CALLBACK launchHelpProc(HWND dialog, UINT message, WPARAM wp, LPARAM lp) {
    if(message == WM_INITDIALOG) {
        const auto& data=*reinterpret_cast<const LaunchHelp*>(lp);
        if(data.manual) SetDlgItemTextW(dialog,101,L"Choose how to start Timeless XI.");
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
    if(message == WM_CLOSE) {EndDialog(dialog,0);return TRUE;}
    if(message != WM_COMMAND) return FALSE;
    switch(LOWORD(wp)) {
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
        case 105:
            if(reinterpret_cast<INT_PTR>(ShellExecuteW(dialog,L"open",L"https://timelessxi.gg/discord/",nullptr,nullptr,SW_SHOWNORMAL))<=32)
                MessageBoxW(dialog,L"Visit timelessxi.gg/discord/ and open #tickets.",L"Timeless XI",MB_OK);
            return TRUE;
        default: return FALSE;
    }
}
extern "C" int tx_launch_help(const wchar_t* summary,int vulkan,int manual,int test) {
    LaunchHelp data={summary,vulkan,manual!=0,test};
    int result=static_cast<int>(DialogBoxParamW(GetModuleHandleW(nullptr),MAKEINTRESOURCEW(812),nullptr,
                                               launchHelpProc,reinterpret_cast<LPARAM>(&data)));
    if(result<0 && !test){
        result=MessageBoxW(nullptr,L"Start Timeless XI once in safe mode? Choose No for a normal start.",
                          L"Timeless XI",MB_YESNOCANCEL|MB_ICONWARNING);
        return result==IDYES?2:result==IDNO?1:0;
    }
    return result;
}
