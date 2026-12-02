const {contextBridge,ipcRenderer}=require('electron');contextBridge.exposeInMainWorld('capturePicker',{sources:()=>ipcRenderer.invoke('sources'),choose:id=>ipcRenderer.send('choose',id)});
