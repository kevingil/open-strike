// Run with swift tools/brand.swift from the project root. Outlines use a 100-unit cap height.
import CoreGraphics
import Foundation
import ImageIO

let chalk = CGColor(red: 0.995, green: 0.965, blue: 0.90, alpha: 1)
let ember = CGColor(red: 1, green: 0.285, blue: 0.20, alpha: 1)
func draw(_ name: String, _ w: Int, _ h: Int, _ paint: (CGContext) -> Void) {
    let context = CGContext(data: nil, width: w * 4, height: h * 4, bitsPerComponent: 8,
        bytesPerRow: w * 16, space: CGColorSpace(name: CGColorSpace.sRGB)!,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    context.translateBy(x: 0, y: CGFloat(h * 4))
    context.scaleBy(x: 4, y: -4)
    paint(context)
    let url = URL(fileURLWithPath: "assets/generated/ui/\(name).png")
    let output = CGImageDestinationCreateWithURL(url as CFURL, "public.png" as CFString, 1, nil)!
    CGImageDestinationAddImage(output, context.makeImage()!, nil)
    precondition(CGImageDestinationFinalize(output))
}
func ink(_ ctx: CGContext, _ contours: [[CGFloat]]) {
    for points in contours {
        ctx.move(to: CGPoint(x: points[0], y: points[1]))
        for i in stride(from: 2, to: points.count, by: 2) {
            ctx.addLine(to: CGPoint(x: points[i], y: points[i + 1]))
        }
        ctx.closePath()
    }
    ctx.fillPath(using: .evenOdd)
}
draw("wordmark", 402, 208) { ctx in
    ctx.concatenate(CGAffineTransform(a: 1, b: 0, c: -0.156, d: 1, tx: 33, ty: 0))
    func letter(_ x: CGFloat, _ outline: [CGFloat], _ holes: [CGFloat]...) {
        ctx.saveGState()
        ctx.translateBy(x: x, y: 0)
        ink(ctx, [outline] + holes)
        ctx.restoreGState()
    }
    let e: [CGFloat] = [0,0, 58,0, 58,20, 24,20, 24,40, 53,40, 53,59, 24,59, 24,80, 58,80, 58,100, 0,100]
    ctx.setFillColor(chalk)
    letter(0, [12,0, 57,0, 69,12, 69,88, 57,100, 12,100, 0,88, 0,12],
           [26,20, 43,20, 45,22, 45,78, 43,80, 26,80, 24,78, 24,22])
    letter(76, [0,0, 56,0, 67,11, 67,57, 56,68, 24,68, 24,100, 0,100],
           [24,20, 41,20, 43,22, 43,46, 41,48, 24,48])
    letter(150,e)
    letter(215,[0,0, 24,0, 48,52, 48,0, 70,0, 70,100, 46,100, 22,49, 22,100, 0,100])
    ctx.setFillColor(ember)
    letter(298,[0,100, 33,0, 46,0, 13,100])
    letter(320,[0,100, 33,0, 46,0, 13,100])
    ctx.translateBy(x: 0, y: 108)
    letter(0,[11,0, 65,0, 65,20, 24,20, 24,35, 65,51, 65,89, 54,100, 0,100, 0,80, 41,80, 41,65, 0,49, 0,11])
    letter(71,[0,0, 66,0, 66,20, 45,20, 45,100, 21,100, 21,20, 0,20])
    letter(143,[0,0, 56,0, 67,11, 67,49, 56,60, 71,100, 45,100, 32,64, 24,64, 24,100, 0,100],
           [24,20, 41,20, 43,22, 43,42, 41,44, 24,44])
    letter(220,[0,0, 24,0, 24,100, 0,100])
    letter(251,[0,0, 24,0, 24,38, 44,0, 70,0, 44,47, 71,100, 44,100, 24,59, 24,100, 0,100])
    letter(327,e)
}
draw("strike", 96, 80) { ctx in
    ctx.setFillColor(ember)
    ink(ctx, [[0,54, 27,0, 96,0, 86,20, 41,20, 34,34, 62,34, 19,80, 29,54]])
    ctx.setFillColor(chalk)
    ink(ctx, [[45,80, 77,28, 94,28, 68,80]])
}
draw("forward", 56, 32) { ctx in
    ctx.setFillColor(CGColor(gray: 1, alpha: 1))
    ink(ctx, [[0,14, 46,14, 35,3, 38,0, 54,16, 38,32, 35,29, 46,18, 0,18]])
}
