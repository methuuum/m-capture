const {app,BrowserWindow,desktopCapturer,ipcMain,dialog,session}=require('electron');
const path=require('node:path');
let main,picker,pending;
app.whenReady().then(()=>{
 const ses=session.defaultSession;
 ses.setDisplayMediaRequestHandler(async (request,callback)=>{
  if(pending || !main || request.frame!==main.webContents.mainFrame){callback({});return;}
  try {
   const sources=await desktopCapturer.getSources({types:['screen','window'],thumbnailSize:{width:320,height:180}});
   if(!sources.length){callback({});return;}
   pending={sources,callback,audio:request.audioRequested};
   picker=new BrowserWindow({width:760,height:560,parent:main,modal:true,autoHideMenuBar:true,title:'Choose recording source',webPreferences:{preload:path.join(__dirname,'preload.js'),contextIsolation:true,nodeIntegration:false,sandbox:true}});
   picker.on('closed',()=>{picker=null;if(pending){const p=pending;pending=null;p.callback({});}});
   picker.loadFile('picker.html').catch(()=>picker?.close());
  }catch(e){if(pending){pending=null;}callback({});}
 });
 ipcMain.handle('sources',e=>{if(e.sender!==picker?.webContents||!pending)return [];return pending.sources.map(s=>({id:s.id,name:s.name,thumbnail:s.thumbnail.toDataURL()}));});
 ipcMain.on('choose', (e,id)=>{if(e.sender!==picker?.webContents||!pending)return;const p=pending;pending=null;const source=p.sources.find(s=>s.id===id);p.callback(source?{video:source,...(p.audio&&process.platform==='win32'?{audio:'loopback'}:{})}:{});picker?.close();});
 ses.setPermissionRequestHandler((wc,permission,callback)=>callback(wc===main?.webContents&&['media','display-capture'].includes(permission)));
 ses.on('will-download',(event,item,wc)=>{if(wc!==main?.webContents){event.preventDefault();return;}const file=dialog.showSaveDialogSync(main,{title:'Save recording',defaultPath:path.join(app.getPath('videos'),item.getFilename())});if(file)item.setSavePath(file);else item.cancel();});
 main=new BrowserWindow({width:1150,height:900,minWidth:760,minHeight:650,autoHideMenuBar:true,title:'M Capture',webPreferences:{contextIsolation:true,nodeIntegration:false,sandbox:true}});
 main.webContents.setWindowOpenHandler(()=>({action:'deny'}));main.webContents.on('will-navigate',e=>e.preventDefault());main.loadFile('index.html');
});
app.on('window-all-closed',()=>app.quit());
