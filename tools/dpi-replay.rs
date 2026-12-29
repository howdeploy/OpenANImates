
use winit::{event_loop::EventLoop,window::Window,dpi::PhysicalSize};
use raw_window_handle::{HasWindowHandle,RawWindowHandle};
#[link(name="user32")]
extern "system" {
    fn SetPropW(h:isize, k:*const u16, v:isize)->i32;
    fn SetWindowPos(h:isize, after:isize, x:i32,y:i32,w:i32,height:i32,flags:u32)->i32;
    fn GetDpiForWindow(h:isize)->u32;
}
#[allow(deprecated)]
fn main(){
    let el=EventLoop::new().unwrap();
    let w=el.create_window(Window::default_attributes().with_visible(false).with_decorations(false)
        .with_transparent(true).with_inner_size(PhysicalSize::new(1800,2304))).unwrap();
    let RawWindowHandle::Win32(handle)=w.window_handle().unwrap().as_raw() else {panic!()};
    let h=handle.hwnd.get();
    let k="OpenANImates.PhysicalCanvas".encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let control=std::env::args().any(|a|a=="--control");
    if !control { unsafe {assert_ne!(SetPropW(h,k.as_ptr(),h),0);} }
    unsafe {assert_ne!(SetWindowPos(h,0,500,0,1800,2304,0x14),0);} let mut prev=0;
    let mut changes=0;
    let mut count=0;
    let mut worst=0;
    let mut last=(0,0);
    for line in std::fs::read_to_string("r47-epoch.log").unwrap().lines().filter(|l|l.starts_with("ANI_WINDOW_EPOCH ")&&l.contains("mode=Transparent")) {
        let v:Vec<_>=line.split("client=").nth(1).unwrap().split_whitespace().next().unwrap().split(',').map(|s|s.parse::<i32>().unwrap()).collect();
        let (x,y)=(v[0],v[1]);
        if last==(x,y){continue}
        last=(x,y);
        unsafe{assert_ne!(SetWindowPos(h,0,x,y,1800,2304,0x15),0);}
        let dpi=unsafe{GetDpiForWindow(h)};
        if prev!=0 && dpi!=prev { changes+=1; }
        if prev!=dpi {println!("DPI {prev} -> {dpi} at ({x},{y})");}
        prev=dpi;
        let p=w.outer_position().unwrap();
        let size=w.inner_size();
        worst=worst.max((x-p.x).abs()).max((y-p.y).abs()).max((size.width as i32-1800).abs()).max((size.height as i32-2304).abs());
        count+=1;
        if control && worst>0 {break;}
    }
    println!("hidden HWND moves={count} dpi_changes={changes} max_geometry_error_px={worst}");
    if !control {assert!(changes>=2 && worst==0);}
}

