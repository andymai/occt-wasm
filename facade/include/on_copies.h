#pragma once

#include <BOPAlgo_Operation.hxx>
#include <BOPAlgo_PaveFiller.hxx>
#include <BOPDS_DS.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <Message_ProgressRange.hxx>
#include <NCollection_List.hxx>
#include <Standard_Failure.hxx>
#include <TopoDS_Shape.hxx>

#include <algorithm>
#include <functional>
#include <vector>

class TopoDS_Edge;
class TopoDS_Face;

// The curves of edges on the flat faces of a boolean. OCCT stores them itself, but not in a
// boolean that leaves its operands alone. That one calculates the same curves again for each use,
// and takes a third longer on boxes.
class PlaneCurves {
  public:
    PlaneCurves() = default;
    PlaneCurves(const PlaneCurves&) = delete;
    PlaneCurves& operator=(const PlaneCurves&) = delete;
    // Takes the curves back from the operands.
    ~PlaneCurves();

    void lendTo(const NCollection_List<TopoDS_Shape>& operands);
    // Edges that the intersection made keep their curves. The others get them on loan.
    void addToIntersection(BOPDS_DS& intersection);

  private:
    void lend(const TopoDS_Edge& edge, const TopoDS_Face& face);

    std::vector<std::function<void()>> undo_;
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
// If the result of a boolean of solids agrees with the operands at points near the faces. This is
// also true for what it cannot check: shells, faces, and solids that are inside out.
bool agreesWithOperands(const SolidBoolean& boolean);

// A boolean that leaves its operands as they were. OCCT writes wider tolerances into them unless
// it is told to copy what it changes. The arena still holds the operands, and other shapes share
// their faces, edges and vertices, so a later call would read those tolerances.
//
// The two-shape constructors of `Boolean` build at once, without the copies. Use
// `SetArguments`, `SetTools` and `Build`.
template <class Boolean> class OnCopies : public Boolean {
  public:
    using Boolean::Boolean;

    void Build(const Message_ProgressRange& range = Message_ProgressRange()) override {
        PlaneCurves curves;
        curves.lendTo(this->myArguments);
        curves.lendTo(this->myTools);

        NCollection_List<TopoDS_Shape> operands = this->myArguments;
        for (const TopoDS_Shape& tool : this->myTools) {
            operands.Append(tool);
        }
        this->SetNonDestructive(true);
        buildOnce(operands, curves, range);
        if (this->HasErrors() || this->Operation() == BOPAlgo_SECTION) {
            return;
        }
        BOPDS_DS& found = *this->myDSFiller->PDS();
        const bool isOpen = hasOpenCurve(found);
        const bool canLoseFaces =
            isOpen || (losesCrossing(found, this->Shape()) && crossesWhereEdgesMeet(found));
        if (!canLoseFaces || agrees()) {
            return;
        }

        // A wider tolerance closes the curves, and joins edges that lie a little apart.
        const double given = this->myFuzzyValue;
        const double size = isOpen ? smallestSize(operands) : 0.0;
        for (const double fuzzy : {isOpen ? 1e-5 * size : 1e-6, isOpen ? 1e-4 * size : 1e-5}) {
            if (fuzzy <= given) {
                continue;
            }
            this->SetFuzzyValue(fuzzy);
            buildOnce(operands, curves, range);
            this->SetFuzzyValue(given);
            if (!this->HasErrors() && BRepCheck_Analyzer(this->Shape()).IsValid() && agrees()) {
                return;
            }
        }
        throw Standard_Failure(isOpen ? "the shapes almost touch where they cross, and OCCT found "
                                        "only a part of their intersection"
                                      : "the shapes cross from a point where their edges meet, and "
                                        "OCCT cannot split their faces there");
    }

  private:
    void buildOnce(const NCollection_List<TopoDS_Shape>& operands, PlaneCurves& curves,
                   const Message_ProgressRange& range) {
        this->NotDone();
        this->Clear();
        intersect(operands);
        if (this->HasErrors()) {
            return;
        }
        curves.addToIntersection(*this->myDSFiller->PDS());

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

    bool agrees() {
        return agreesWithOperands({*this->myDSFiller, this->myArguments, this->myTools,
                                   this->Operation(), this->Shape()});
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
        this->myDSFiller->SetNonDestructive(this->myNonDestructive);
        this->myDSFiller->SetGlue(this->myGlue);
        this->myDSFiller->SetUseOBB(this->myUseOBB);
        this->SetAttributes();
        this->myDSFiller->Perform(Message_ProgressRange());
        this->GetReport()->Merge(this->myDSFiller->GetReport());
    }
};
