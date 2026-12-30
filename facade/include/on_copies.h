#pragma once

#include <BOPAlgo_Operation.hxx>
#include <BOPAlgo_PaveFiller.hxx>
#include <BOPDS_DS.hxx>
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
        this->NotDone();
        this->Clear();
        this->SetNonDestructive(true);
        this->IntersectShapes(operands, Message_ProgressRange());
        if (!this->HasErrors() && this->Operation() != BOPAlgo_SECTION &&
            hasOpenCurve(*this->myDSFiller->PDS())) {
            closeIntersection(operands);
        }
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

  private:
    void closeIntersection(const NCollection_List<TopoDS_Shape>& operands) {
        const double given = this->myFuzzyValue;
        const double size = smallestSize(operands);
        bool closed = false;
        for (const double share : {1e-5, 1e-4}) {
            this->Clear();
            this->SetFuzzyValue(std::max(given, share * size));
            this->IntersectShapes(operands, Message_ProgressRange());
            closed = !this->HasErrors() && !hasOpenCurve(*this->myDSFiller->PDS());
            if (closed) {
                break;
            }
        }
        this->SetFuzzyValue(given);
        if (!closed) {
            throw Standard_Failure("the shapes almost touch where they cross, and OCCT found only "
                                   "a part of their intersection");
        }
    }
};
