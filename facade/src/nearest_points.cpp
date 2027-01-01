// The distance of two shapes, with a second search between their faces.
//
// For two faces, OCCT starts one search at the nearest pair of sample points.
// It drops a result across the seam of a loft, which is not periodic, and
// leaves one on the border of a face to an edge search that can miss it.
// The search here starts at each local minimum of the samples and stays within
// the faces. It only replaces a distance with that of two points on the shapes.

#include "nearest_points.h"
#include "point_in_solid.h"

#include <BRepAdaptor_Surface.hxx>
#include <BRepBndLib.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRepTools.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <Bnd_Box.hxx>
#include <GeomAbs_SurfaceType.hxx>
#include <Precision.hxx>
#include <Standard_Failure.hxx>
#include <TopAbs_ShapeEnum.hxx>
#include <TopAbs_State.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Face.hxx>
#include <gp_Pnt2d.hxx>
#include <gp_Vec.hxx>

#include <algorithm>
#include <array>
#include <cmath>
#include <limits>
#include <utility>
#include <vector>

namespace occtwasm {
namespace {

// As fine as the samples OCCT takes.
constexpr int kSamples = 20;
constexpr int kCount = kSamples * kSamples;
constexpr int kMaxSteps = 50;
constexpr double kResolution = 1.0e-10;

struct FaceSamples {
    explicit FaceSamples(const TopoDS_Face& f) : face(f), surface(f) {
        BRepBndLib::Add(face, box);
        BRepTools::UVBounds(face, low[0], high[0], low[1], high[1]);
        if (surface.GetType() == GeomAbs_Torus) {
            // OCCT measures a torus at sections 45 degrees apart, so the box of a
            // tilted one is too small by up to 1 - cos(22.5 degrees) of the radius.
            box.Enlarge(0.08 * surface.Torus().MinorRadius());
        }
    }

    std::array<double, 2> parameters(int sample) const {
        return {low[0] + (sample / kSamples + 0.5) * (high[0] - low[0]) / kSamples,
                low[1] + (sample % kSamples + 0.5) * (high[1] - low[1]) / kSamples};
    }

    void sample() {
        if (points.size() == kCount) {
            return;
        }
        points.clear();
        for (int i = 0; i < kCount; i++) {
            const auto [u, v] = parameters(i);
            points.push_back(surface.Value(u, v).XYZ());
        }
        for (int i = 0; i + kSamples < kCount; i++) {
            if (i % kSamples + 1 < kSamples) {
                reach = std::max({reach, (points[i + kSamples + 1] - points[i]).Modulus(),
                                  (points[i + kSamples] - points[i + 1]).Modulus()});
            }
        }
    }

    bool contains(double u, double v) const {
        BRepClass_FaceClassifier classifier(face, gp_Pnt2d(u, v), BRep_Tool::Tolerance(face));
        return classifier.State() == TopAbs_IN || classifier.State() == TopAbs_ON;
    }

    TopoDS_Face face;
    BRepAdaptor_Surface surface;
    Bnd_Box box;
    std::array<double, 2> low{}, high{};
    std::vector<gp_XYZ> points;
    // The longest diagonal of a cell of the samples.
    double reach = 0;
};

using Parameters = std::array<double, 4>;

struct Start {
    double distance;
    int onA;
    int onB;
};

// Solves the symmetric system, or fails when it is not positive definite.
bool solve(std::array<Parameters, 4> matrix, Parameters& x) {
    for (int i = 0; i < 4; i++) {
        if (!(matrix[i][i] > 0)) {
            return false;
        }
        for (int j = i + 1; j < 4; j++) {
            const double factor = matrix[j][i] / matrix[i][i];
            for (int k = i; k < 4; k++) {
                matrix[j][k] -= factor * matrix[i][k];
            }
            x[j] -= factor * x[i];
        }
    }
    for (int i = 3; i >= 0; i--) {
        for (int j = i + 1; j < 4; j++) {
            x[i] -= matrix[i][j] * x[j];
        }
        x[i] /= matrix[i][i];
    }
    return true;
}

// A damped Newton search for the nearest pair of points of two surfaces. A
// parameter that reaches the end of its range stays there as long as the
// distance falls towards the outside.
double refine(const FaceSamples& a, const FaceSamples& b, Parameters& at) {
    const Parameters low{a.low[0], a.low[1], b.low[0], b.low[1]};
    const Parameters high{a.high[0], a.high[1], b.high[0], b.high[1]};
    const auto squareDistance = [&](const Parameters& p) {
        return a.surface.Value(p[0], p[1]).SquareDistance(b.surface.Value(p[2], p[3]));
    };

    double damping = 1.0e-3;
    double current = squareDistance(at);
    for (int step = 0; step < kMaxSteps; step++) {
        gp_Pnt pa, pb;
        gp_Vec au, av, auu, avv, auv, bu, bv, buu, bvv, buv;
        a.surface.D2(at[0], at[1], pa, au, av, auu, avv, auv);
        b.surface.D2(at[2], at[3], pb, bu, bv, buu, bvv, buv);
        const gp_Vec gap(pb, pa);
        const std::array<gp_Vec, 4> first{au, av, -bu, -bv};
        const std::array<std::array<double, 4>, 4> bend{{{gap.Dot(auu), gap.Dot(auv), 0, 0},
                                                         {gap.Dot(auv), gap.Dot(avv), 0, 0},
                                                         {0, 0, -gap.Dot(buu), -gap.Dot(buv)},
                                                         {0, 0, -gap.Dot(buv), -gap.Dot(bvv)}}};

        Parameters fall, scale;
        std::array<bool, 4> isFixed;
        for (int i = 0; i < 4; i++) {
            fall[i] = -gap.Dot(first[i]);
            scale[i] = first[i].SquareMagnitude();
            isFixed[i] = (at[i] <= low[i] && fall[i] < 0) || (at[i] >= high[i] && fall[i] > 0);
        }
        const double largest = *std::max_element(scale.begin(), scale.end());
        std::array<Parameters, 4> curvature{};
        for (int i = 0; i < 4; i++) {
            for (int j = 0; j < 4; j++) {
                curvature[i][j] =
                    isFixed[i] || isFixed[j] ? 0 : first[i].Dot(first[j]) + bend[i][j];
            }
            if (isFixed[i]) {
                fall[i] = 0;
                curvature[i][i] = 1;
            }
        }

        bool isBetter = false;
        double moved = 0;
        for (; !isBetter && damping < 1.0e12; damping *= isBetter ? 0.1 : 10) {
            std::array<Parameters, 4> damped = curvature;
            for (int i = 0; i < 4; i++) {
                damped[i][i] += damping * std::max(scale[i], 1.0e-12 * largest);
            }
            Parameters change = fall;
            if (!solve(damped, change)) {
                continue;
            }
            Parameters next;
            moved = 0;
            for (int i = 0; i < 4; i++) {
                next[i] = std::clamp(at[i] + change[i], low[i], high[i]);
                moved = std::max(moved, std::abs(next[i] - at[i]) * std::sqrt(scale[i]));
            }
            const double distance = squareDistance(next);
            isBetter = distance < current;
            if (isBetter) {
                at = next;
                current = distance;
            } else if (moved < kResolution) {
                break;
            }
        }
        if (!isBetter || moved < kResolution) {
            break;
        }
    }
    return std::sqrt(current);
}

// The samples of one face whose distance to the other face is smaller than at
// the samples around them. Of equal neighbours, only the first one counts, so
// two parallel faces do not give a start at each sample.
void addLocalMinima(const std::vector<double>& distances, const std::vector<int>& partners,
                    bool isA, std::vector<Start>& starts) {
    for (int index = 0; index < kCount; index++) {
        const int i = index / kSamples, j = index % kSamples;
        bool isLowest = true;
        for (int k = std::max(i - 1, 0); isLowest && k <= std::min(i + 1, kSamples - 1); k++) {
            for (int l = std::max(j - 1, 0); l <= std::min(j + 1, kSamples - 1); l++) {
                const int near = k * kSamples + l;
                isLowest = isLowest && (near < index ? distances[index] < distances[near]
                                                     : distances[index] <= distances[near]);
            }
        }
        if (isLowest) {
            const int other = partners[index];
            starts.push_back(
                {std::sqrt(distances[index]), isA ? index : other, isA ? other : index});
        }
    }
}

void searchFaces(FaceSamples& a, FaceSamples& b, NearestPoints& best) {
    a.sample();
    b.sample();

    std::vector<double> fromA(kCount, std::numeric_limits<double>::max()), fromB = fromA;
    std::vector<int> nearestB(kCount), nearestA(kCount);
    for (int i = 0; i < kCount; i++) {
        for (int j = 0; j < kCount; j++) {
            const double square = (a.points[i] - b.points[j]).SquareModulus();
            if (square < fromA[i]) {
                fromA[i] = square;
                nearestB[i] = j;
            }
            if (square < fromB[j]) {
                fromB[j] = square;
                nearestA[j] = i;
            }
        }
    }

    std::vector<Start> starts;
    addLocalMinima(fromA, nearestB, true, starts);
    addLocalMinima(fromB, nearestA, false, starts);
    std::sort(starts.begin(), starts.end(),
              [](const Start& x, const Start& y) { return x.distance < y.distance; });

    for (const Start& start : starts) {
        if (start.distance - a.reach - b.reach >= best.distance) {
            break;
        }
        const auto [uA, vA] = a.parameters(start.onA);
        const auto [uB, vB] = b.parameters(start.onB);
        Parameters at{uA, vA, uB, vB};
        const double distance = refine(a, b, at);
        if (distance < best.distance - Precision::Confusion() && a.contains(at[0], at[1]) &&
            b.contains(at[2], at[3])) {
            best = {distance, a.surface.Value(at[0], at[1]), b.surface.Value(at[2], at[3])};
        }
    }
}

// The faces of a shape that have a surface and an end.
std::vector<FaceSamples> facesOf(const TopoDS_Shape& shape) {
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> faces;
    TopExp::MapShapes(shape, TopAbs_FACE, faces);
    std::vector<FaceSamples> samples;
    samples.reserve(faces.Extent());
    for (int i = 1; i <= faces.Extent(); i++) {
        samples.emplace_back(TopoDS::Face(faces(i)));
        const Bnd_Box& box = samples.back().box;
        if (box.IsVoid() || box.IsOpen() ||
            samples.back().surface.GetType() == GeomAbs_OtherSurface) {
            samples.pop_back();
        }
    }
    return samples;
}

// A point of one shape inside the other, where OCCT found one. Its claim can be
// wrong, and then it did not look for another one.
std::optional<gp_Pnt> innerPoint(const TopoDS_Shape& a, const TopoDS_Shape& b,
                                 const BRepExtrema_DistShapeShape& found) {
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> verticesOfB;
    TopExp::MapShapes(b, TopAbs_VERTEX, verticesOfB);
    const gp_Pnt claimed = found.PointOnShape1(1);
    if (!isOutside(verticesOfB.Contains(found.SupportOnShape1(1)) ? a : b, claimed)) {
        return claimed;
    }
    for (const auto& [solid, other] : {std::pair{a, b}, std::pair{b, a}}) {
        if (solid.ShapeType() != TopAbs_SOLID && solid.ShapeType() != TopAbs_COMPSOLID) {
            continue;
        }
        // Where the surfaces do not meet, one vertex decides for all that is connected to it.
        for (const auto& [part, whole] :
             {std::pair{TopAbs_SHELL, TopAbs_SHAPE}, std::pair{TopAbs_FACE, TopAbs_SHELL},
              std::pair{TopAbs_EDGE, TopAbs_FACE}, std::pair{TopAbs_VERTEX, TopAbs_EDGE}}) {
            for (TopExp_Explorer ex(other, part, whole); ex.More(); ex.Next()) {
                const TopExp_Explorer vertex(ex.Current(), TopAbs_VERTEX);
                if (!vertex.More()) {
                    continue;
                }
                const gp_Pnt point = BRep_Tool::Pnt(TopoDS::Vertex(vertex.Current()));
                const BRepClass3d_SolidClassifier classifier(solid, point, 1.0e-3);
                if (classifier.State() == TopAbs_IN && !isOutside(solid, point)) {
                    return point;
                }
            }
        }
    }
    return std::nullopt;
}

// OCCT looks for a point inside a solid, but not inside a compound.
TopoDS_Compound withoutInside(const TopoDS_Shape& shape) {
    TopoDS_Compound compound;
    BRep_Builder builder;
    builder.MakeCompound(compound);
    builder.Add(compound, shape);
    return compound;
}

} // namespace

std::optional<NearestPoints> nearestPoints(const TopoDS_Shape& a, const TopoDS_Shape& b) {
    BRepExtrema_DistShapeShape extrema(a, b);
    if (!extrema.IsDone() || extrema.NbSolution() == 0) {
        return std::nullopt;
    }
    if (extrema.InnerSolution()) {
        if (const auto point = innerPoint(a, b, extrema)) {
            return NearestPoints{0, *point, *point};
        }
        return nearestPoints(withoutInside(a), withoutInside(b));
    }
    NearestPoints best{extrema.Value(), extrema.PointOnShape1(1), extrema.PointOnShape2(1)};
    if (best.distance <= Precision::Confusion() || !TopExp_Explorer(a, TopAbs_FACE).More() ||
        !TopExp_Explorer(b, TopAbs_FACE).More()) {
        return best;
    }

    std::vector<FaceSamples> facesA = facesOf(a);
    std::vector<FaceSamples> facesB = facesOf(b);
    struct Pair {
        double gap;
        FaceSamples* a;
        FaceSamples* b;
    };
    std::vector<Pair> pairs;
    for (FaceSamples& faceA : facesA) {
        for (FaceSamples& faceB : facesB) {
            // The nearest points of two flat faces include one on an edge.
            const bool areFlat = faceA.surface.GetType() == GeomAbs_Plane &&
                                 faceB.surface.GetType() == GeomAbs_Plane;
            const double gap = faceA.box.Distance(faceB.box);
            if (!areFlat && gap < best.distance) {
                pairs.push_back({gap, &faceA, &faceB});
            }
        }
    }
    std::sort(pairs.begin(), pairs.end(),
              [](const Pair& x, const Pair& y) { return x.gap < y.gap; });
    for (const Pair& pair : pairs) {
        if (pair.gap >= best.distance) {
            break;
        }
        try {
            searchFaces(*pair.a, *pair.b, best);
        } catch (const Standard_Failure&) { // no second derivatives on this surface
        }
    }
    return best;
}

} // namespace occtwasm
