#pragma once

#include <BOPAlgo_Operation.hxx>
#include <BOPAlgo_PaveFiller.hxx>
#include <BOPDS_DS.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepTools_History.hxx>
#include <BRep_CurveRepresentation.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_TVertex.hxx>
#include <Message_ProgressRange.hxx>
#include <NCollection_List.hxx>
#include <Standard_Failure.hxx>
#include <TopoDS_Shape.hxx>

#include <algorithm>
#include <vector>

// The operands of a boolean, while OCCT writes into them: wider tolerances, and curves of edges on
// faces. OCCT can also work without that, but then it gives a wrong result for some shapes.
class BorrowedOperands {
  public:
    explicit BorrowedOperands(const NCollection_List<TopoDS_Shape>& operands);
    BorrowedOperands(const BorrowedOperands&) = delete;
    BorrowedOperands& operator=(const BorrowedOperands&) = delete;
    ~BorrowedOperands() {
        restore();
    }

    // Makes the operands as they were. The result keeps what OCCT wrote: it gets copies of the
    // vertices and edges that changed, and `history` gets the shapes that this replaces.
    TopoDS_Shape giveBack(const TopoDS_Shape& result, BRepTools_History& history);
    void restore();

  private:
    struct Flags {
        bool isModified, isChecked;
    };
    struct Vertex {
        Handle(BRep_TVertex) stored;
        double tolerance;
        Flags flags;
    };
    struct Edge {
        Handle(BRep_TEdge) stored;
        double tolerance;
        Flags flags;
        NCollection_List<Handle(BRep_CurveRepresentation)> curves;
    };
    std::vector<Vertex> vertices_;
    std::vector<Edge> edges_;
};

// Where two faces cross, the curve between them ends only at the border of one of the faces. This
// is true when a curve ends inside both. OCCT stops a curve early where the faces are almost
// tangent, for example at the points where two tori touch while they cross. The faces are then
// not split, and the boolean gives a wrong volume with no error.
bool hasOpenCurve(const BOPDS_DS& intersection);
// The diagonal of the smallest shape. It is 0 when each shape is infinite.
double smallestSize(const NCollection_List<TopoDS_Shape>& shapes);

// An intersection that forgets the curve around a point where two faces only touch. Rounding can
// leave such a curve, for example between a ball and a wall. OCCT takes it for a hole in both
// faces, and gives a wrong volume or stops with a WASM trap.
class CurveFiller : public BOPAlgo_PaveFiller {
  public:
    using BOPAlgo_PaveFiller::BOPAlgo_PaveFiller;

    // For a section, where the curve is the result.
    bool keepsTouches = false;

  protected:
    void PerformFF(const Message_ProgressRange& range) override;
};

struct SolidBoolean {
    BOPAlgo_PaveFiller& intersection;
    const NCollection_List<TopoDS_Shape>& objects;
    const NCollection_List<TopoDS_Shape>& tools;
    BOPAlgo_Operation operation;
    const TopoDS_Shape& result;
};
// If an edge where two faces cross is not in the result. Each boolean of two solids keeps such an
// edge, except where the faces only touch. With more solids, it can also be inside another one.
bool losesCrossing(BOPDS_DS& intersection, const TopoDS_Shape& result);
// If two faces cross from a point where their edges meet. OCCT does not split the curve at that
// point, and it can lose the faces there, for example when the edges are partly the same.
bool crossesWhereEdgesMeet(BOPDS_DS& intersection);
// If the box of the result shows that a complete solid is missing, or that one is there too much.
// Where two solids almost touch, OCCT can find no curve, and then takes one to be in the other.
bool hasWrongExtent(const SolidBoolean& boolean);
// If a torus or a freeform face meets a curved face. OCCT can miss a curve between them, or a part
// of it, where they are almost parallel, as between a ball and a tube of the same radius.
bool canMissCurve(BOPDS_DS& intersection);
// If the result of a boolean of solids agrees with the operands at points near the faces. This is
// also true for what it cannot check: shells, faces, and solids that are inside out.
bool agreesWithOperands(const SolidBoolean& boolean);

// A boolean that leaves its operands as they were. The arena still holds them, and other shapes
// share their faces, edges and vertices, so a later call would read the tolerances that OCCT
// writes into them.
//
// The two-shape constructors of `Boolean` build at once, without the copies. Use
// `SetArguments`, `SetTools` and `Build`.
template <class Boolean> class OnCopies : public Boolean {
  public:
    using Boolean::Boolean;

    void Build(const Message_ProgressRange& range = Message_ProgressRange()) override {
        NCollection_List<TopoDS_Shape> operands = this->myArguments;
        for (const TopoDS_Shape& tool : this->myTools) {
            operands.Append(tool);
        }
        // For `SimplifyResult`, which must not change the faces that the result shares.
        this->SetNonDestructive(true);

        BorrowedOperands borrowed(operands);
        buildOnce(operands, range);
        if (this->HasErrors()) {
            return;
        }
        BOPDS_DS& found = *this->myDSFiller->PDS();
        const bool isSolid = this->Operation() != BOPAlgo_SECTION;
        const bool isOpen = isSolid && hasOpenCurve(found);
        const bool isSwallowed = isSolid && !isOpen && hasWrongExtent(boolean());
        const bool isAtCorner = isSolid && !isOpen && !isSwallowed &&
                                losesCrossing(found, this->Shape()) && crossesWhereEdgesMeet(found);
        const bool canLoseFaces =
            isOpen || isSwallowed || isAtCorner || (isSolid && canMissCurve(found));
        this->myShape = borrowed.giveBack(this->myShape, *this->myHistory);
        if (!canLoseFaces || agreesWithOperands(boolean())) {
            return;
        }

        // A wider tolerance closes the curves, and joins edges that lie a little apart.
        const double given = this->myFuzzyValue;
        const double size = isAtCorner ? 0.0 : smallestSize(operands);
        const std::vector<double> wider = isOpen       ? std::vector{1e-5 * size, 1e-4 * size}
                                          : isAtCorner ? std::vector{1e-6, 1e-5}
                                                       : std::vector{1e-6, 3e-5, 1e-4 * size};
        for (const double fuzzy : wider) {
            if (fuzzy <= given) {
                continue;
            }
            this->SetFuzzyValue(fuzzy);
            buildOnce(operands, range);
            this->SetFuzzyValue(given);
            if (this->HasErrors()) {
                borrowed.restore();
                continue;
            }
            this->myShape = borrowed.giveBack(this->myShape, *this->myHistory);
            if (BRepCheck_Analyzer(this->Shape()).IsValid() && agreesWithOperands(boolean())) {
                return;
            }
        }
        throw Standard_Failure(isAtCorner
                                   ? "the shapes cross from a point where their edges meet, and "
                                     "OCCT cannot split their faces there"
                                   : "the shapes almost touch where they cross, and OCCT found "
                                     "only a part of their intersection");
    }

  private:
    void buildOnce(const NCollection_List<TopoDS_Shape>& operands,
                   const Message_ProgressRange& range) {
        this->NotDone();
        this->Clear();
        intersect(operands);
        if (this->HasErrors()) {
            return;
        }

        // The base class deletes the intersection only while it is marked as its own.
        struct Keep {
            bool& own;
            explicit Keep(bool& flag) : own(flag) {
                own = false;
            }
            ~Keep() {
                own = true;
            }
        } keep(this->myIsIntersectionNeeded);
        Boolean::Build(range);
    }

    SolidBoolean boolean() {
        return {*this->myDSFiller, this->myArguments, this->myTools, this->Operation(),
                this->Shape()};
    }

    // What `IntersectShapes` of the base class does, with a `CurveFiller`.
    void intersect(const NCollection_List<TopoDS_Shape>& operands) {
        delete this->myDSFiller;
        auto* filler = new CurveFiller(this->myAllocator);
        filler->keepsTouches = this->Operation() == BOPAlgo_SECTION;
        this->myDSFiller = filler;
        this->myDSFiller->SetArguments(operands);
        this->myDSFiller->SetRunParallel(this->myRunParallel);
        this->myDSFiller->SetFuzzyValue(this->myFuzzyValue);
        this->myDSFiller->SetGlue(this->myGlue);
        this->myDSFiller->SetUseOBB(this->myUseOBB);
        this->SetAttributes();
        this->myDSFiller->Perform(Message_ProgressRange());
        this->GetReport()->Merge(this->myDSFiller->GetReport());
    }
};
