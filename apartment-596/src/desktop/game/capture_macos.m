#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <Foundation/Foundation.h>
#import <CoreMedia/CoreMedia.h>
#import <CoreVideo/CoreVideo.h>
#import <CoreGraphics/CoreGraphics.h>

API_AVAILABLE(macos(12.3))
@interface AniDisplay : NSObject<SCStreamOutput,SCStreamDelegate>
@property(nonatomic,strong) SCStream *stream;
@property(nonatomic,strong) NSData *latest;
@property(atomic) BOOL stopped;
@property(atomic) BOOL failed;
@property(atomic) CGRect bounds;
@end

@implementation AniDisplay
- (void)stream:(SCStream *)stream didStopWithError:(NSError *)error {
    self.failed = YES;
}
- (void)stream:(SCStream *)stream didOutputSampleBuffer:(CMSampleBufferRef)sample
        ofType:(SCStreamOutputType)type {
    if (self.stopped || type != SCStreamOutputTypeScreen || !CMSampleBufferIsValid(sample)) return;
    CVPixelBufferRef buffer = CMSampleBufferGetImageBuffer(sample);
    if (!buffer || CVPixelBufferGetWidth(buffer)!=1280 || CVPixelBufferGetHeight(buffer)!=720) return;
    if (CVPixelBufferLockBaseAddress(buffer,kCVPixelBufferLock_ReadOnly)!=kCVReturnSuccess) return;
    size_t stride = CVPixelBufferGetBytesPerRow(buffer);
    const uint8_t *base = CVPixelBufferGetBaseAddress(buffer);
    NSMutableData *frame = [NSMutableData dataWithLength:1280*720*4];
    uint8_t *out = frame.mutableBytes;
    for (size_t y=0;y<720;y++) {
        const uint8_t *src = base+y*stride;
        for (size_t x=0;x<1280;x++,src+=4,out+=4) {
            out[0]=src[2]; out[1]=src[1]; out[2]=src[0]; out[3]=255;
        }
    }
    CVPixelBufferUnlockBaseAddress(buffer,kCVPixelBufferLock_ReadOnly);
    @synchronized(self) { self.latest = frame; }
}
@end

void *ani_display_open(size_t index) {
    if (@available(macOS 12.3,*)) {
        @autoreleasepool {
            AniDisplay *receiver = [AniDisplay new];
            [SCShareableContent getShareableContentExcludingDesktopWindows:NO onScreenWindowsOnly:YES
                completionHandler:^(SCShareableContent *content, NSError *error) {
                if (error || !content.displays.count) { receiver.failed = YES; return; }
                NSMutableArray *exclude = [NSMutableArray array];
                for (SCRunningApplication *app in content.applications) {
                    if (app.processID == NSProcessInfo.processInfo.processIdentifier) [exclude addObject:app];
                }
                if (!exclude.count) { receiver.failed = YES; return; }
                SCDisplay *display = content.displays[index<content.displays.count?index:0];
                receiver.bounds = CGDisplayBounds(display.displayID);
                SCContentFilter *filter = [[SCContentFilter alloc] initWithDisplay:display
                    excludingApplications:exclude exceptingWindows:@[]];
                SCStreamConfiguration *config = [SCStreamConfiguration new];
                config.width=1280; config.height=720;
                config.pixelFormat=kCVPixelFormatType_32BGRA;
                config.minimumFrameInterval=CMTimeMake(1,30);
                config.queueDepth=3;
                config.showsCursor=NO;
                SCStream *stream = [[SCStream alloc] initWithFilter:filter configuration:config delegate:receiver];
                NSError *err = nil;
                dispatch_queue_t queue = dispatch_queue_create("org.openanimates.display", DISPATCH_QUEUE_SERIAL);
                if (![stream addStreamOutput:receiver type:SCStreamOutputTypeScreen sampleHandlerQueue:queue error:&err]) {
                    receiver.failed = YES; return;
                }
                @synchronized(receiver) {
                    if (receiver.stopped) return;
                    receiver.stream = stream;
                    [stream startCaptureWithCompletionHandler:^(NSError *problem) {
                        if (problem) receiver.failed = YES;
                        if (receiver.stopped) [stream stopCaptureWithCompletionHandler:nil];
                    }];
                }
            }];
            return (__bridge_retained void *)receiver;
        }
    }
    return NULL;
}
void ani_display_bounds(void *handle, double *out) {
    if (@available(macOS 12.3,*)) {
        AniDisplay *receiver = (__bridge AniDisplay *)handle;
        CGRect r = receiver.bounds;
        out[0]=r.origin.x; out[1]=r.origin.y;
        out[2]=r.size.width; out[3]=r.size.height;
    }
}
int ani_cursor_to(double x, double y) {
    return CGWarpMouseCursorPosition(CGPointMake(x,y));
}
int ani_cursor_get(double *out) {
    CGEventRef event = CGEventCreate(NULL);
    if (!event) return 0;
    CGPoint p = CGEventGetLocation(event);
    CFRelease(event);
    out[0] = p.x; out[1] = p.y;
    return 1;
}
int ani_display_frame(void *handle, uint8_t *dst) {
    if (@available(macOS 12.3,*)) {
        @autoreleasepool {
            AniDisplay *receiver = (__bridge AniDisplay *)handle;
            if (receiver.failed) return -1;
            NSData *data;
            @synchronized(receiver) { data=receiver.latest; receiver.latest=nil; }
            if (!data) return 0;
            memcpy(dst,data.bytes,1280*720*4);
            return 1;
        }
    }
    return -1;
}
void ani_display_close(void *handle) {
    if (@available(macOS 12.3,*)) {
        @autoreleasepool {
            AniDisplay *receiver = (__bridge_transfer AniDisplay *)handle;
            @synchronized(receiver) {
                receiver.stopped = YES;
                [receiver.stream stopCaptureWithCompletionHandler:nil];
                receiver.stream = nil;
            }
        }
    }
}
