use tao::{event_loop::{ControlFlow, EventLoopBuilder}, window::WindowBuilder};
use wry::WebViewBuilder;

const CHROME: &str = r#"
(()=>{
 const mount=()=>{
  if(!document.documentElement||document.getElementById('__aurel_bar'))return;
  const bar=document.createElement('div');bar.id='__aurel_bar';
  bar.innerHTML=`<div class="brand"><span class="dot"></span>AUREL</div><button id="ab_back" title="Back">‹</button><button id="ab_forward" title="Forward">›</button><button id="ab_reload" title="Reload">↻</button><form id="ab_form"><span class="lock">◇</span><input id="ab_url" aria-label="Address or search" spellcheck="false"><button class="go">Go</button></form><button id="ab_ads" title="Toggle basic ad cleanup">✦ ADS ON</button><span class="private">◈ PRIVATE</span><div class="window-controls"><button id="ab_min" title="Minimize">−</button><button id="ab_max" title="Maximize">□</button><button id="ab_close" title="Close">×</button></div>`;
  const style=document.createElement('style');style.textContent=`html{scroll-padding-top:68px!important}body{padding-top:60px!important}#__aurel_bar{position:fixed;z-index:2147483647;top:8px;left:10px;right:10px;height:48px;transition:transform .28s ease,opacity .28s ease;opacity:1;transform:translateY(0);display:flex;align-items:center;gap:8px;padding:0 12px;border:1px solid #ffffff35;border-radius:18px;background:linear-gradient(112deg,rgba(255,255,255,.20) 0%,rgba(180,220,255,.09) 18%,rgba(255,255,255,.025) 42%,rgba(135,170,255,.10) 72%,rgba(255,255,255,.16) 100%);backdrop-filter:blur(2px) saturate(1.9);-webkit-backdrop-filter:blur(2px) saturate(1.9);box-shadow:0 8px 32px #0004,inset 0 1px 0 #ffffff9c,inset 0 -1px 0 #95caff55,inset 1px 0 0 #ffffff60,inset -1px 0 0 #ffffff60;color:#f5f7fb;font:13px system-ui,-apple-system,Segoe UI,sans-serif;overflow:hidden}#__aurel_bar *{box-sizing:border-box}#__aurel_bar .brand{font-weight:700;letter-spacing:2px;margin:0 8px;white-space:nowrap}#__aurel_bar .dot{display:inline-block;width:8px;height:8px;border-radius:50%;background:#8bc7ff;margin-right:7px;box-shadow:0 0 12px #8bc7ff}#__aurel_bar button{border:0;border-radius:11px;background:#ffffff12;color:#fff;height:32px;min-width:32px;font-size:19px;cursor:pointer}#__aurel_bar button:hover{background:#ffffff28}#__aurel_bar .window-controls{display:flex;align-items:center;gap:2px;margin-left:4px;padding-left:7px;border-left:1px solid #ffffff35}#__aurel_bar .window-controls button{width:37px;min-width:37px;height:38px;border-radius:10px;font:16px system-ui}#__aurel_bar #ab_close:hover{background:#e5484d;color:white}#__aurel_bar #ab_ads{font-size:10px;letter-spacing:.6px;padding:0 9px;color:#b8f2d7}#__aurel_bar.hidden{transform:translateY(-70px);opacity:.08;pointer-events:none}#__aurel_edge{position:fixed;z-index:2147483646;top:0;left:0;right:0;height:5px}#__aurel_bar form{height:34px;display:flex;align-items:center;gap:8px;flex:1;min-width:80px;padding:0 8px 0 12px;border-radius:12px;background:#ffffff16;border:1px solid #ffffff18}#__aurel_bar .lock{opacity:.8}#__aurel_bar input{color:white;background:transparent;border:0;outline:0;width:100%;font:13px system-ui}#__aurel_bar .go{font-size:12px;height:26px;min-width:42px}.private{font-size:10px;letter-spacing:1px;color:#c7b7ff;white-space:nowrap;margin:0 6px}@media(max-width:600px){#__aurel_bar .brand{display:none}#__aurel_bar .private{display:none}}`;
  document.documentElement.append(style,bar);document.documentElement.append(Object.assign(document.createElement("div"),{id:"__aurel_edge"}));
  const input=bar.querySelector('#ab_url');const form=bar.querySelector('form');
  let hideTimer;const show=()=>{bar.classList.remove('hidden');clearTimeout(hideTimer);hideTimer=setTimeout(()=>{if(!bar.matches(':hover')&&!input.matches(':focus'))bar.classList.add('hidden')},1400)};document.getElementById('__aurel_edge').onmouseenter=show;bar.onmouseenter=()=>bar.classList.remove('hidden');bar.onmouseleave=show;input.onfocus=()=>bar.classList.remove('hidden');input.onblur=show;show();
  const adSelectors='[id*=ad-],[id^=ad_],[class*=advert],[class*=sponsor],[data-ad],[data-ad-slot],.adsbygoogle,iframe[src*=doubleclick],iframe[src*=googlesyndication]';let adsOn=localStorage.getItem('aurel_ads')!=='off';const cleanAds=()=>{if(adsOn)document.querySelectorAll(adSelectors).forEach(el=>{if(!bar.contains(el)){el.dataset.aurelHidden='1';el.style.setProperty('display','none','important')}})};const adButton=bar.querySelector('#ab_ads');const paintAds=()=>{adButton.textContent=adsOn?'✦ ADS ON':'✧ ADS OFF';adButton.style.color=adsOn?'#b8f2d7':'#fff'};adButton.onclick=()=>{adsOn=!adsOn;localStorage.setItem('aurel_ads',adsOn?'on':'off');paintAds();cleanAds()};paintAds();new MutationObserver(cleanAds).observe(document.documentElement,{childList:true,subtree:true});cleanAds();
  const sync=()=>{try{input.value=location.href}catch(_){input.value=''}};sync();
  form.addEventListener('submit',e=>{e.preventDefault();let q=input.value.trim();if(!q)return;let u;if(/^https?:\/\//i.test(q))u=q;else if(/^[\w-]+\.[a-z]{2,}([/:?#].*)?$/i.test(q))u='https://'+q;else u='https://www.google.com/search?q='+encodeURIComponent(q);location.assign(u)});
  bar.querySelector('#ab_back').onclick=()=>history.back();bar.querySelector('#ab_forward').onclick=()=>history.forward();bar.querySelector('#ab_reload').onclick=()=>location.reload();bar.querySelector('#ab_min').onclick=()=>window.ipc.postMessage('minimize');bar.querySelector('#ab_max').onclick=()=>window.ipc.postMessage('maximize');bar.querySelector('#ab_close').onclick=()=>window.ipc.postMessage('close');bar.querySelector('.brand').onmousedown=e=>{if(e.button===0)window.ipc.postMessage('drag')};
  addEventListener('popstate',sync);addEventListener('hashchange',sync);input.addEventListener('focus',()=>input.select());
 };
 if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',mount,{once:true});else mount();
 new MutationObserver(mount).observe(document.documentElement,{childList:true});
})();
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop=EventLoopBuilder::<String>::with_user_event().build();
    let proxy=event_loop.create_proxy();
    let window=WindowBuilder::new().with_title("Aurel · Private Browser").with_decorations(false).with_inner_size(tao::dpi::LogicalSize::new(1280.0,820.0)).build(&event_loop).map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?;
    let _webview=WebViewBuilder::new().with_url("https://www.google.com").with_initialization_script(CHROME).with_ipc_handler(move |request| { let _=proxy.send_event(request.body().clone()); }).build(&window)?;
    event_loop.run(move |event,_,control_flow|{
        *control_flow=ControlFlow::Wait;
        match event { tao::event::Event::UserEvent(command)=>match command.as_str(){"close"=>*control_flow=ControlFlow::Exit,"minimize"=>window.set_minimized(true),"maximize"=>window.set_maximized(!window.is_maximized()),"drag"=>{let _=window.drag_window();},_=>{}}, tao::event::Event::WindowEvent{event:tao::event::WindowEvent::CloseRequested,..}=>*control_flow=ControlFlow::Exit,_=>{} }
    });
}





