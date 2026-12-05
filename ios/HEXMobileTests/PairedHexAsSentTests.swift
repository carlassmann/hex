import XCTest
@testable import HEX

final class PairedHexAsSentTests: XCTestCase {
    func testThePairedHexTextGoesInAsSent() {
        let sent = "Kann er das oder kann er das nicht? Uh, I think so"
        let stages = DictationPipeline.Stages.asSent(sent)
        XCTAssertEqual(stages.formatted, sent)
        XCTAssertEqual(stages.heard, sent)
        XCTAssertNil(stages.translated)
    }
}
