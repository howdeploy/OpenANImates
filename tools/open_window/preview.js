import * as T from "three";
import { GLTFLoader } from "/three/examples/jsm/loaders/GLTFLoader.js";
import { OrbitControls } from "/three/examples/jsm/controls/OrbitControls.js";

const el = id => document.getElementById(id);
const vec = (x, y, z) => new T.Vector3(x, y, z);
const world = node => node.getWorldPosition(vec());
const rotation = node => node.getWorldQuaternion(new T.Quaternion());
const identity = new T.Quaternion();
// Recorded OpenANI-1 idle loop, seed 31. X/Z tilt per spine joint, in degrees.
// Sampled every 0.3 s with a 0.9 s overlap to close the loop.
const idleTorso = [
  [-1.436, -1.962, 0.236, 0.344, 0.275, 0.331],
  [-1.009, -2.373, 0.186, 0.56, 0.213, 0.546],
  [-0.553, -2.231, 0.077, 0.671, 0.083, 0.653],
  [-0.821, -2.462, 0.07, 0.738, 0.065, 0.713],
  [-0.964, -2.42, 0.12, 0.8, 0.112, 0.766],
  [-1.069, -2.462, 0.254, 1.027, 0.246, 0.99],
  [-1.052, -2.522, 0.311, 1.198, 0.296, 1.156],
  [-1.094, -2.054, 0.324, 1.064, 0.32, 1.027],
  [-0.899, -1.593, 0.321, 0.886, 0.324, 0.853],
  [-1.182, -1.64, 0.301, 0.648, 0.309, 0.622],
  [-1.647, -1.999, 0.349, 0.571, 0.364, 0.544],
  [-1.996, -2.534, 0.385, 0.658, 0.408, 0.629],
  [-2.337, -2.596, 0.452, 0.823, 0.473, 0.788],
  [-2.14, -1.853, 0.35, 0.78, 0.377, 0.758],
  [-1.493, -1.218, 0.199, 0.401, 0.229, 0.383],
  [-1.359, -0.361, 0.156, -0.081, 0.2, -0.092],
  [-1.432, -0.679, 0.163, -0.082, 0.214, -0.095]
];

function envelope(t, [a, b, c, d]) {
  return T.MathUtils.smootherstep(t, a, b) * (1 - T.MathUtils.smootherstep(t, c, d));
}

function reach(t, contacts, lag) {
  const first = contacts[0], last = contacts.at(-1);
  let travel = T.MathUtils.smootherstep(t,0.30+lag,first) * (1-T.MathUtils.smootherstep(t,last,2.45+lag));
  if (contacts.length === 2) {
    const recoil = first + (last-first)*0.48;
    travel -= 0.30 * envelope(t,[first,recoil,recoil,last]);
  }
  return travel;
}

function rotateWorld(node, delta, weight) {
  const parent = rotation(node.parent);
  const local = parent.clone().invert().multiply(identity.clone().slerp(delta, weight)).multiply(parent);
  node.quaternion.premultiply(local).normalize();
}

function palmFrame(along, normal) {
  const x = along.clone().normalize();
  const z = x.clone().cross(normal).normalize();
  return new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(x, z.clone().cross(x), z));
}

async function start() {
  const canvas = el("model"), overlay = el("overlay"), ctx = overlay.getContext("2d");
  const renderer = new T.WebGLRenderer({canvas, alpha: true, antialias: true});
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  const [gltf, motion] = await Promise.all([
    new GLTFLoader().loadAsync("/model.glb"),
    fetch("/motion.json").then(response => response.json())
  ]);
  const scene = new T.Scene();
  const actor = new T.Group();
  scene.add(actor, new T.HemisphereLight(0xfffaf0, 0x9caeb7, 2.0));
  actor.add(gltf.scene);
  const key = new T.DirectionalLight(0xfff1de, 2.2);
  key.position.set(2, 4, 3);
  scene.add(key);
  const camera = new T.OrthographicCamera(-1, 1, 1, -1, 0.02, 30);
  const orbit = new OrbitControls(camera, canvas);
  orbit.enablePan = false;
  orbit.minZoom = 0.65;
  orbit.maxZoom = 2.8;
  orbit.minPolarAngle = Math.PI * 0.16;
  orbit.maxPolarAngle = Math.PI * 0.84;

  const bone = name => {
    const node = gltf.scene.getObjectByName(name);
    if (!node?.isBone) throw new Error("Нет кости " + name);
    return node;
  };
  const bones = Object.fromEntries(["chest","spine","neck","head","leftEye","rightEye","leftUpperLeg","rightUpperLeg"].map(name => [name,bone(name)]));
  const arms = ["left","right"].map((side,i) => {
    const joint = part => bone(side+part);
    const wrist = joint("Hand");
    const middle = joint("MiddleProximal");
    const index = joint("IndexProximal");
    const little = joint("LittleProximal");
    const sign = i === 0 ? 1 : -1;
    const across = world(index).sub(world(little)).normalize();
    const normal = world(middle).sub(world(wrist)).cross(across).normalize().multiplyScalar(sign);
    const digits = [];
    for (const finger of ["Thumb","Index","Middle","Ring","Little"]) {
      const phalanges = ["Proximal","Intermediate","Distal"].map(suffix => gltf.scene.getObjectByName(side+finger+suffix)).filter(Boolean);
      if (phalanges.length < 2) continue;
      for (const [j,node] of phalanges.entries()) {
        const next = phalanges[j+1];
        const along = next ? world(next).sub(world(node)) : world(node).sub(world(phalanges[j-1]));
        const fold = finger === "Thumb" ? normal.clone().multiplyScalar(0.6).addScaledVector(across,-0.8) : normal;
        const axis = along.cross(fold).normalize().applyQuaternion(rotation(node).invert());
        digits.push({node,axis,finger});
      }
    }
    const tip = joint("IndexDistal");
    const tipPosition = world(tip);
    const tipLocal = tip.worldToLocal(tipPosition.clone().addScaledVector(tipPosition.clone().sub(world(joint("IndexIntermediate"))),0.75));
    const upper = joint("UpperArm"), lower = joint("LowerArm");
    return {upper,lower,wrist,middle,index,little,tip,tipLocal,digits,sign,side,
      shoulder:world(upper), upperLength:world(upper).distanceTo(world(lower)),
      lowerLength:world(lower).distanceTo(world(wrist)), fingerLength:world(wrist).distanceTo(tip.localToWorld(tipLocal.clone()))};
  });
  const pelvis = bone("hips"), restPelvis = pelvis.position.clone();
  const legs = ["left","right"].map(s => [bone(s+"UpperLeg"),bone(s+"LowerLeg"),bone(s+"Foot")]);
  const toes = [bone("leftToes"),bone("rightToes")];
  const swayJoints = [bones.spine, bones.chest, gltf.scene.getObjectByName("upperChest")]
    .map(node => node?.isBone ? {node, basis: rotation(node)} : null);
  const driven = [pelvis, ...legs.flat(), ...toes, ...swayJoints.filter(Boolean).map(j => j.node),
    bones.neck, bones.head, bones.leftEye, bones.rightEye];
  for (const arm of arms) driven.push(arm.upper,arm.lower,arm.wrist,...arm.digits.map(d => d.node));
  const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
  const side = world(bones.leftUpperLeg).sub(world(bones.rightUpperLeg)).normalize();
  const hips = world(bones.leftUpperLeg).lerp(world(bones.rightUpperLeg), 0.5);
  const turnPivots = toes.map(toe => hips.clone().lerp(world(toe),0.45));
  const up = world(bones.chest).sub(hips);
  up.addScaledVector(side, -up.dot(side)).normalize();
  const front = side.clone().cross(up).normalize();
  if (front.dot(world(bone("leftToes")).sub(world(bone("leftFoot")))) < 0) front.negate();
  const direction = ([x,y,z]) => vec().addScaledVector(side,x).addScaledVector(up,y).addScaledVector(front,z).normalize();
  // Start the preview from an easy standing pose rather than the GLB's rigging pose.
  for (const arm of arms) {
    aim(arm.upper,arm.lower,direction([arm.sign*0.34,-0.94,0.06]),0.86);
    aim(arm.lower,arm.wrist,direction([arm.sign*0.11,-0.93,0.34]),0.78);
  }
  const rest = new Map(driven.map(node => [node,node.quaternion.clone()]));
  const eyelids = [];
  gltf.scene.traverse(mesh => {
    const index = mesh.morphTargetDictionary?.["まばたき"];
    if (index !== undefined) eyelids.push([mesh.morphTargetInfluences,index,mesh.morphTargetInfluences[index]]);
  });
  const frameHeight = world(bones.head).y * 1.40;
  orbit.target.copy(hips);
  camera.position.copy(orbit.target).addScaledVector(front, 3.2);
  orbit.update();

  const chains = [["hips","spine","chest","neck","head"]];
  for (const prefix of ["left","right"]) {
    chains.push(["chest", ...["Shoulder","UpperArm","LowerArm","Hand"].map(n => prefix+n)]);
    chains.push(["hips", ...["UpperLeg","LowerLeg","Foot","Toes"].map(n => prefix+n)]);
    for (const finger of ["Thumb","Index","Middle","Ring","Little"]) {
      chains.push([prefix+"Hand", ...["Proximal","Intermediate","Distal"].map(n => prefix+finger+n)]);
    }
  }
  const skeletonFor = root => chains.map(chain => chain.map(name => root.getObjectByName(name)).filter(n => n?.isBone));
  const skeleton = skeletonFor(gltf.scene);
  const notebook = motion.notebook;
  const turnSeconds = 1.95, turnMotion = motion.backTurn;
  const screenRelease = turnSeconds + turnMotion.glanceSeconds * turnMotion.glances.length;
  const legLength = legs.reduce((sum,[hip,knee,foot]) =>
    sum + world(hip).distanceTo(world(knee)) + world(knee).distanceTo(world(foot)), 0) / 2;
  const vertical = vec(0,1,0), pitchAxis = up.clone().cross(front).normalize();
  const swap = motion.avatarChange;
  const armLift = seconds => T.MathUtils.smootherstep(seconds,...swap.raise);
  const firstAvatar = {root:gltf.scene, pelvis, spine:bones.spine, legs, arms, legLength, skeleton};
  const ankleCenter = limbs => world(limbs[0][2]).lerp(world(limbs[1][2]),0.5);
  const standingFeet = ankleCenter(legs), standingHeight = world(bones.head).y - standingFeet.y;
  let secondAvatar, swapFromSecond = false, shownSecond = false, swapBounds;
  let phase = "LaunchingApp", end = motion.look[3];
  let backSelected = false, fromTurn = 0, shownTurn = 0, fromFocus = 0, shownFocus = 0;
  let turnSign = 1, stepWidth = 0, torsoTilt = 0;
  let t = 0, playing = false, started = 0, raf = 0;
  let width, height;
  let variant = Math.floor(Math.random()*4);
  let contact = vec(), ring = 0, open = 0;
  let interruptedPose = null, interruptedPelvis = null;
  let ambientStart = 0, ambientTime = 0;

  function aim(joint, child, direction, weight) {
    const along = world(child).sub(world(joint)).normalize();
    rotateWorld(joint,new T.Quaternion().setFromUnitVectors(along,direction),weight);
  }

  function placeWrist(arm, goal, pole) {
    placeLimb(arm.upper,arm.lower,arm.wrist,goal,pole);
  }

  function placeLimb(upper, lower, tip, goal, pole) {
    const start = world(upper), mid = world(lower), end = world(tip);
    const a = start.distanceTo(mid), b = mid.distanceTo(end);
    const original = end.clone().sub(start).normalize();
    const line = goal.clone().sub(start);
    const length = T.MathUtils.clamp(line.length(),Math.abs(a-b)+1e-5,a+b-1e-5);
    line.normalize();
    const bend = pole ? pole.clone().addScaledVector(line,-pole.dot(line)).normalize() : mid.sub(start);
    if (!pole) {
      bend.addScaledVector(original,-bend.dot(original)).normalize()
        .applyQuaternion(new T.Quaternion().setFromUnitVectors(original,line));
    }
    const along = (a*a-b*b+length*length)/(2*length);
    const elbow = line.clone().multiplyScalar(along).addScaledVector(bend,Math.sqrt(Math.max(0,a*a-along*along)));
    aim(upper,lower,elbow.normalize(),1);
    aim(lower,tip,start.addScaledVector(line,length).sub(world(lower)).normalize(),1);
  }

  function pinFingertip(arm, point, lock) {
    if (lock <= 0) return;
    const wristRotation = rotation(arm.wrist);
    const tip = arm.tip.localToWorld(arm.tipLocal.clone());
    placeWrist(arm, world(arm.wrist).addScaledVector(point.clone().sub(tip),lock));
    rotateWorld(arm.wrist,wristRotation.multiply(rotation(arm.wrist).invert()),1);
  }

  function orientHand(arm, fingers, palm, weight) {
    const along = world(arm.middle).sub(world(arm.wrist)).normalize();
    const across = world(arm.index).sub(world(arm.little));
    const current = palmFrame(along,along.clone().cross(across).multiplyScalar(arm.sign));
    const target = palmFrame(fingers,palm);
    const wrist = rotation(arm.wrist);
    const delta = identity.clone().slerp(target.multiply(current.invert()),weight);
    const desired = delta.clone().multiply(wrist);
    const axis = world(arm.wrist).sub(world(arm.lower)).normalize();
    const sign = delta.w < 0 ? -1 : 1;
    const twist = 2 * Math.atan2(sign * vec(delta.x,delta.y,delta.z).dot(axis), sign * delta.w);
    rotateWorld(arm.lower, new T.Quaternion().setFromAxisAngle(axis, T.MathUtils.clamp(twist*0.63,-1.05,1.05)), 1);
    const remaining = desired.multiply(rotation(arm.wrist).invert());
    const angle = remaining.angleTo(identity);
    rotateWorld(arm.wrist, remaining, angle > 1.75 ? 1.75/angle : 1);
  }

  const book = new T.Group(), pen = new T.Group();
  actor.add(book,pen);
  const cover = new T.MeshStandardMaterial({color:0x2b4a4f});
  const paper = new T.MeshStandardMaterial({color:0xfcefd1});
  const lacquer = new T.MeshStandardMaterial({color:0x2c3a50});
  const gold = new T.MeshStandardMaterial({color:0xdfb061,metalness:0.38,roughness:0.42});
  const acrossBook = side.clone().negate();
  const away = front.clone().addScaledVector(up,-0.27).normalize();
  const normal = up.clone().addScaledVector(front,0.27).normalize();
  const z = acrossBook.clone().cross(normal);
  const zSign = Math.sign(z.dot(away));
  book.quaternion.setFromRotationMatrix(new T.Matrix4().makeBasis(acrossBook,normal,z));
  const penUp = vec(0,1,0), penHeight = 0.315;
  for (const sign of [-1,1]) {
    const leaf = new T.Group();
    leaf.position.set(sign*0.135,0.09*0.135,0);
    leaf.rotation.z = sign*Math.atan(0.09);
    book.add(leaf);
    for (const [w,h,d,y,material] of [[0.280,0.010,0.374,-0.025,cover],[0.271,0.020,0.358,-0.01,paper]]) {
      const layer = new T.Mesh(new T.BoxGeometry(w,h,d),material);
      layer.position.y = y;
      leaf.add(layer);
    }
  }
  for (const [r1,r0,lo,hi,material] of [[0.009,0.009,0.035,penHeight,lacquer],
    [0.009,0,0,0.035,gold],[0.010,0.010,0.267,0.28,gold]]) {
    const part = new T.Mesh(new T.CylinderGeometry(r1,r0,hi-lo,14),material);
    part.position.y = (lo+hi)/2;
    pen.add(part);
  }
  const inkGeometry = new T.BufferGeometry();
  const inkPoints = new T.BufferAttribute(new Float32Array(notebook.words.length*24*6*3),3);
  inkGeometry.setAttribute("position",inkPoints);
  const inkMesh = new T.Mesh(inkGeometry,new T.MeshBasicMaterial({color:0x2c3a50,side:T.DoubleSide}));
  inkMesh.frustumCulled = false;
  book.add(inkMesh);
  book.visible = pen.visible = false;

  function stroke([start,end,row],u) {
    const a = 6*Math.PI*u;
    return new T.Vector2(start+(end-start)*u+0.003*Math.sin(a),row+0.009*Math.sin(a)+0.003*Math.sin(2*a));
  }
  const smooth = T.MathUtils.smootherstep;
  function showInk(progress) {
    let count = 0;
    for (const [i,word] of notebook.words.entries()) {
      const drawn = smooth(progress-i,0,0.76);
      for (let k=0;k<24 && k/24<drawn;k++) {
        const a = stroke(word,k/24), b = stroke(word,Math.min((k+1)/24,drawn));
        for (const [p,e] of [[a,-1],[a,1],[b,1],[a,-1],[b,1],[b,-1]]) {
          inkPoints.setXYZ(count++,p.x,Math.abs(p.x)*0.09+0.0015,(p.y+e*0.0026)*zSign);
        }
      }
    }
    inkPoints.needsUpdate = true;
    inkGeometry.setDrawRange(0,count);
  }

  function findHandSurfaces(wrist) {
    const handNodes = new Set();
    wrist.traverse(node => handNodes.add(node));
    const surfaces = [];
    gltf.scene.traverseVisible(mesh => {
      if (!mesh.isMesh) return;
      if (!mesh.isSkinnedMesh) {
        if (handNodes.has(mesh)) {
          const vertices = Array.from({length:mesh.geometry.attributes.position.count},(_,i) => i);
          surfaces.push({mesh,vertices});
        }
        return;
      }
      const {skinIndex,skinWeight} = mesh.geometry.attributes;
      const belongs = mesh.skeleton.bones.map(b => handNodes.has(b));
      if (!belongs.includes(true)) return;
      const vertices = [];
      for (let v=0;v<skinWeight.count;v++) {
        let strongest = 0;
        for (let k=1;k<4;k++) {
          if (skinWeight.getComponent(v,k)>skinWeight.getComponent(v,strongest)) strongest = k;
        }
        if (belongs[skinIndex.getComponent(v,strongest)]) vertices.push(v);
      }
      if (vertices.length) surfaces.push({mesh,vertices});
    });
    return surfaces;
  }

  let handSurfaces;
  function placeBook(left,bs) {
    gltf.scene.updateMatrixWorld(true);
    book.position.copy(world(left.middle)).addScaledVector(acrossBook,0.10*bs).addScaledVector(away,0.07*bs);
    const palmHeight = book.position.dot(normal);
    let top = palmHeight;
    const point = vec();
    for (const {node} of left.digits) {
      point.setFromMatrixPosition(node.matrixWorld);
      top = Math.max(top,point.dot(normal));
    }
    top += 0.09*world(left.middle).distanceTo(world(left.wrist));
    for (const {mesh,vertices} of handSurfaces) {
      for (const v of vertices) {
        mesh.getVertexPosition(v,point).applyMatrix4(mesh.matrixWorld);
        top = Math.max(top,point.dot(normal));
      }
    }
    book.position.addScaledVector(normal,top-palmHeight+notebook.coverClearance*bs);
    book.scale.setScalar(bs);
  }

  function relaxFingers(arm,weight) {
    for (const {node,axis,finger} of arm.digits) {
      const bend = finger==="Ring" || finger==="Little" ? 0.12 : finger==="Middle" ? 0.08 : 0.04;
      node.rotateOnAxis(axis,bend*weight);
    }
  }

  function writingPose() {
    const [left,right] = arms;
    const m = notebook, size = left.upperLength + left.lowerLength;
    const progress = T.MathUtils.clamp((t-m.start)/m.period,0,m.words.length);
    const i = Math.min(Math.floor(progress),m.words.length-1), u = progress-i;
    const next = Math.min(i+1,m.words.length-1), hop = next===i ? 0 : smooth(u,0.76,1);
    const uv = stroke(m.words[i],smooth(u,0,0.76)).lerp(stroke(m.words[next],0),hop);
    const lift = 0.043*Math.sin(Math.PI*hop)**2 + 0.075*(1-smooth(t,0.90,m.start)+smooth(t,3.64,3.96));
    const look = envelope(t,m.look);
    const pitch = up.clone().cross(front).normalize(), yaw = front.clone().cross(acrossBook).normalize();
    for (const [node,tilt,track] of [[bones.chest,0.075,0.08],[bones.neck,0.16,0.16],
      [bones.head,0.33,0.4],[bones.leftEye,0.14,0.75],[bones.rightEye,0.14,0.75]]) {
      const q = new T.Quaternion().setFromAxisAngle(yaw,(uv.x-0.12)*look*track)
        .multiply(new T.Quaternion().setFromAxisAngle(pitch,tilt*look));
      rotateWorld(node,q,1);
    }
    const hold = envelope(t,m.hold), hover = envelope(t,m.hover);
    const sway = Math.sin(3.4*t);
    const supportGoal = world(left.upper).lerp(world(right.upper),0.5)
      .addScaledVector(side,0.27*size).addScaledVector(up,-0.48*size).addScaledVector(front,0.55*size);
    blendWrist(left,supportGoal,side.clone().addScaledVector(up,-0.6).addScaledVector(front,-0.4),hold);
    orientHand(left,acrossBook.clone().multiplyScalar(0.8).addScaledVector(away,0.6),normal,hold);
    relaxFingers(left,hold);

    const bs = size*envelope(t,m.book), ps = size*envelope(t,m.pen);
    book.visible = bs>0.00001;
    pen.visible = ps>0.00001;
    if (hover>0 || book.visible) placeBook(left,bs);
    if (book.visible) showInk(progress);

    pen.position.copy(book.position).addScaledVector(acrossBook,uv.x*bs).addScaledVector(away,uv.y*bs)
      .addScaledVector(normal,(0.09*Math.abs(uv.x)+0.0015)*bs+lift*size);
    const axis = normal.clone().addScaledVector(acrossBook,0.26+0.06*sway).addScaledVector(away,-0.20).normalize();
    pen.quaternion.setFromUnitVectors(penUp,axis);
    pen.scale.setScalar(ps);

    if (hover>0) {
      const palmGoal = pen.position.clone().addScaledVector(axis,penHeight*ps)
        .addScaledVector(penUp,(m.hoverGap+0.014*sway)*size);
      const along = away.clone().multiplyScalar(0.80).addScaledVector(acrossBook,-0.45)
        .addScaledVector(normal,-0.18-0.08*sway).normalize();
      const pole = acrossBook.clone().addScaledVector(up,-0.65);
      const joints = [right.upper,right.lower,right.wrist];
      const before = joints.map(node => node.quaternion.clone());
      const halfPalm = world(right.wrist).distanceTo(world(right.middle))*0.5;
      placeWrist(right,palmGoal.clone().addScaledVector(along,-halfPalm),pole);
      orientHand(right,along,normal.clone().negate(),1);

      const palmOffset = world(right.middle).sub(world(right.wrist)).multiplyScalar(0.5);
      const orientation = rotation(right.wrist);
      placeWrist(right,palmGoal.sub(palmOffset));
      rotateWorld(right.wrist,orientation.multiply(rotation(right.wrist).invert()),1);
      joints.forEach((node,i) => node.quaternion.slerp(before[i],1-hover));
      relaxFingers(right,hover);
    }
  }

  function blendWrist(arm,goal,pole,weight) {
    const a = arm.upper.quaternion.clone(), b = arm.lower.quaternion.clone();
    placeWrist(arm,goal,pole);
    arm.upper.quaternion.slerp(a,1-weight);
    arm.lower.quaternion.slerp(b,1-weight);
  }

  function glance(seconds) {
    const beat = seconds / turnMotion.glanceSeconds, n = turnMotion.glances.length;
    const i = Math.floor(beat) % n, next = (i+1) % n;
    return new T.Vector2(...turnMotion.glances[i]).lerp(new T.Vector2(...turnMotion.glances[next]),
      T.MathUtils.smootherstep(beat % 1,0.54,0.98));
  }

  function chooseTurnStyle() {
    if (fromTurn !== 0 || !(phase === "InspectScreen" || (phase === "TurnBack" && backSelected))) return;
    turnSign = Math.random() < 0.5 ? -1 : 1;
    stepWidth = (2*Math.random()-1)*turnMotion.stepWidthVariation;
    torsoTilt = (2*Math.random()-1)*T.MathUtils.degToRad(turnMotion.torsoTiltDegrees);
  }

  function turnProgress(seconds) {
    const t = T.MathUtils.clamp(seconds/turnSeconds,0,1);
    const half = Math.min(t,1-t), u = Math.min(4*half,1);
    const distance = (0.25*u**3*(1-0.5*u) + Math.max(0,half-0.25))/0.75;
    return t <= 0.5 ? distance : 1-distance;
  }

  function backPose(p, focus, breath) {
    const roles = turnSign < 0 ? [1,0] : [0,1];
    const travel = roles.map(i => smooth(p,...turnMotion.travel[i]));
    const swivel = roles.map(i => smooth(p,...turnMotion.swivel[i]));
    const heel = roles.map(i => 0.25*envelope(p,turnMotion.heel[i]));
    const load = turnSign*(envelope(p,turnMotion.loadLeft)-envelope(p,turnMotion.loadRight));
    const lead = turnSign*envelope(p,[0,0.16,0.32,0.83]);
    const torsoPitch = torsoTilt*smooth(p,0,0.22);
    const attention = smooth(p,0.56,0.98)*focus, stance = smooth(p,0.35,1)*(1-focus);
    const gaze = glance(t).multiplyScalar(attention);
    const eyes = glance(t+0.14).multiplyScalar(attention).addScaledVector(gaze,-0.78);
    const feet = legs.map(([,,foot]) => [world(foot),rotation(foot)]);
    const balls = toes.map(world), toeRotations = toes.map(rotation);
    const span = balls[0].clone().sub(balls[1]);
    span.y = 0;
    const turnPivot = turnPivots[turnSign < 0 ? 0 : 1];
    const marks = balls.map((ball,i) => ball.clone().sub(turnPivot)
      .addScaledVector(span,(i === 0 ? 1 : -1)*travel[i]*stepWidth)
      .applyAxisAngle(vertical,turnSign*Math.PI*(travel[i]-p)).add(turnPivot));
    const shift = marks[1].clone().lerp(marks[0],0.5+0.36*load).sub(balls[0].clone().lerp(balls[1],0.5));
    shift.y = -0.014*Math.abs(load)*legLength;
    shift.addScaledVector(up,-0.018*stance*legLength).addScaledVector(front,-0.075*stance*legLength);
    const plant = smooth(p,0,0.035);
    const targets = legs.map(([hip,knee],i) => {
      const yaw = new T.Quaternion().setFromAxisAngle(vertical,turnSign*Math.PI*(swivel[i]-p));
      const roll = yaw.clone().multiply(new T.Quaternion().setFromAxisAngle(pitchAxis,heel[i]));
      const lift = turnMotion.clearance[roles[i]]*4*travel[i]*(1-travel[i]);
      const ankle = feet[i][0];
      const goal = ankle.clone().sub(balls[i]).applyQuaternion(roll).add(marks[i]).addScaledVector(vertical,lift*legLength);
      const root = world(hip), mid = world(knee);
      const reach = 0.998*(root.distanceTo(mid)+mid.distanceTo(ankle));
      const d = root.add(shift).sub(goal);
      const height = Math.sqrt(Math.max(0,reach*reach-d.x*d.x-d.z*d.z));
      shift.y -= Math.max(0,d.y-height)*plant;
      return {yaw,roll,goal};
    });
    pelvis.position.copy(pelvis.parent.worldToLocal(world(pelvis).add(shift)));
    for (const [node,yaw,pitch,roll] of [
      [pelvis,0,0.061*stance,0],
      [bones.spine,0.12*lead+0.13*gaze.x,0.070*attention+0.045*stance+0.013*breath+0.60*torsoPitch,-0.055*load],
      [bones.chest,0.20*lead+0.14*gaze.x,0.045*attention+0.40*torsoPitch,0.020*load],
      [bones.neck,0.25*lead+0.18*gaze.x,0.34*gaze.y-0.045*stance,0],
      [bones.head,0.40*lead+0.33*gaze.x,0.66*gaze.y-0.050*attention,0.055*gaze.x],
      [arms[0].upper,0,0.13*load,-0.042*Math.abs(lead)], [arms[1].upper,0,-0.13*load,0.042*Math.abs(lead)],
      [bones.leftEye,eyes.x,eyes.y,0], [bones.rightEye,eyes.x,eyes.y,0]
    ]) {
      const q = new T.Quaternion().setFromAxisAngle(up,yaw)
        .multiply(new T.Quaternion().setFromAxisAngle(pitchAxis,pitch))
        .multiply(new T.Quaternion().setFromAxisAngle(front,roll));
      rotateWorld(node,q,1);
    }
    const weight = Math.max(stance,plant);
    if (!weight) return;
    for (const [i,chain] of legs.entries()) {
      const [hip,knee,foot] = chain, footRotation = feet[i][1];
      const saved = chain.map(node => node.quaternion.clone());
      const {yaw,roll,goal} = targets[i];
      placeLimb(hip,knee,foot,goal,front.clone().applyQuaternion(yaw));
      rotateWorld(foot,roll.multiply(footRotation).multiply(rotation(foot).invert()),1);
      chain.forEach((node,j) => node.quaternion.slerp(saved[j],1-weight));
      if (plant > 0) rotateWorld(toes[i],yaw.multiply(toeRotations[i]).multiply(rotation(toes[i]).invert()),weight);
    }
  }

  function boundsForSwap(rig) {
    rig.root.updateWorldMatrix(true,true);
    const box = new T.Box3().setFromObject(rig.root,true);
    for (const {upper,lower,wrist} of rig.arms) {
      const shoulder = world(upper);
      const length = shoulder.distanceTo(world(lower)) + world(lower).distanceTo(world(wrist));
      for (const sign of [-1,1]) {
        box.expandByPoint(shoulder.clone().addScaledVector(vec(sign*0.75,1.35,sign*0.75),length));
      }
    }
    return box;
  }

  async function loadSecondAvatar() {
    // Capture the first avatar's standing bounds before other clips can turn or move it.
    swapBounds = boundsForSwap(firstAvatar);
    const {scene:model} = await new GLTFLoader().loadAsync("/second.glb");
    const root = new T.Group();
    root.add(model);
    const joint = name => {
      const node = model.getObjectByName(name);
      if (!node?.isBone) throw Error("Нет кости " + name);
      return node;
    };
    const limbs = ["left","right"].map(s => ["UpperLeg","LowerLeg","Foot"].map(part => joint(s+part)));
    const toe = world(joint("leftToes")).sub(world(limbs[0][2]));
    root.rotation.y = Math.atan2(front.x,front.z) - Math.atan2(toe.x,toe.z);
    const stature = world(joint("head")).y - ankleCenter(limbs).y;
    if (!(stature > 0)) throw Error("Некорректная высота модели");
    root.scale.setScalar(standingHeight/stature);
    root.position.copy(standingFeet.clone().sub(ankleCenter(limbs)));
    const secondArms = ["left","right"].map((s,i) => {
      const [upper,lower,wrist] = ["UpperArm","LowerArm","Hand"].map(part => joint(s+part));
      const sign = i === 0 ? 1 : -1;
      aim(upper,lower,direction([sign*0.34,-0.94,0.06]),0.86);
      aim(lower,wrist,direction([sign*0.11,-0.93,0.34]),0.78);
      return {upper,lower,wrist,sign};
    });
    const hips = joint("hips"), spine = joint("spine"), restHips = hips.position.clone();
    const joints = [hips,spine,...limbs.flat(),...secondArms.flatMap(a => [a.upper,a.lower])];
    const neutral = joints.map(node => node.quaternion.clone());
    const rig = {root, pelvis:hips, spine, legs:limbs, arms:secondArms, skeleton:skeletonFor(root),
      legLength:limbs.reduce((sum,[a,b,c]) => sum + world(a).distanceTo(world(b)) + world(b).distanceTo(world(c)),0)/2,
      reset() {
        hips.position.copy(restHips);
        joints.forEach((node,i) => node.quaternion.copy(neutral[i]));
      }
    };
    swapBounds.union(boundsForSwap(rig));
    root.visible = false;
    actor.add(root);
    secondAvatar = rig;
    el("welcome").disabled = false;
  }

  function outgoingPose(rig) {
    const [start,bottom,push,standing] = swap.crouch;
    const dip = T.MathUtils.smoothstep(t,start,bottom) * (1-T.MathUtils.smoothstep(t,push,standing));
    const raise = armLift(t);
    const yaw = T.MathUtils.degToRad(swap.turnDegrees)*dip;
    const hipTurn = new T.Quaternion().setFromAxisAngle(up,0.4*yaw);
    const bodyTurn = new T.Quaternion().setFromAxisAngle(up,yaw);
    if (dip > 0) {
      const feet = rig.legs.map(chain => [world(chain[2]),rotation(chain[2])]);
      const shift = -swap.depth*dip*rig.legLength;
      const goal = world(rig.pelvis).addScaledVector(vertical,shift).addScaledVector(front,0.48*shift);
      rig.pelvis.position.copy(rig.pelvis.parent.worldToLocal(goal));
      rotateWorld(rig.pelvis,hipTurn,1);
      const kneeForward = front.clone().applyQuaternion(hipTurn);
      rig.legs.forEach(([a,b,c],i) => {
        placeLimb(a,b,c,feet[i][0],kneeForward);
        rotateWorld(c,feet[i][1].multiply(rotation(c).invert()),1);
      });
    }
    const lean = new T.Quaternion().setFromAxisAngle(pitchAxis,T.MathUtils.degToRad(swap.leanDegrees)*dip-0.045*raise);
    rotateWorld(rig.spine,bodyTurn.clone().multiply(lean).multiply(hipTurn.clone().invert()),1);
    const armWeight = raise + (1-raise)*0.7*dip;
    for (const {upper,lower,wrist,sign} of rig.arms) {
      for (const [joint,child,low,high] of [
        [upper,lower,[sign*0.22,-0.83,0.50],[sign*0.68,0.67,0.30]],
        [lower,wrist,[sign*0.09,-0.55,0.83],[sign*0.16,0.96,0.19]]
      ]) {
        const path = direction(low.map((value,i) => T.MathUtils.lerp(value,high[i],raise)));
        aim(joint,child,path.applyQuaternion(bodyTurn),armWeight);
      }
    }
  }

  function drawSwapPanel(enter,leave) {
    const {min,max} = swapBounds;
    const rect = new T.Box2();
    for (const x of [min.x,max.x]) for (const y of [min.y,max.y]) for (const z of [min.z,max.z]) {
      const p = vec(x,y,z).applyMatrix4(actor.matrixWorld).project(camera);
      rect.expandByPoint(new T.Vector2((1+p.x)*width/2,(1-p.y)*height/2));
    }
    rect.expandByScalar(5);
    const margin = (rect.max.x-rect.min.x)*(swap.panelWidthScale-1)/2;
    rect.expandByVector(new T.Vector2(margin,0));
    const y = progress => T.MathUtils.lerp(rect.max.y,rect.min.y,progress);
    let top = y(enter);
    if (t < swap.raise[1]) {
      const [left,right] = (shownSecond ? secondAvatar : firstAvatar).arms;
      const wristY = (project(left.wrist)[1] + project(right.wrist)[1])/2;
      const phase = (t-swap.raise[0])/(swap.raise[1]-swap.raise[0]);
      const follow = envelope(phase,swap.wristFollow);
      top = T.MathUtils.lerp(top,T.MathUtils.clamp(wristY,rect.min.y,rect.max.y),follow);
    }
    ctx.fillStyle = "#000";
    ctx.fillRect(rect.min.x,top,rect.max.x-rect.min.x,y(leave)-top);
  }


  function applyRecordedSway(seconds, weight) {
    if (weight <= 0 || reducedMotion.matches) return;
    const frame = (seconds / 0.3) % idleTorso.length, index = Math.floor(frame);
    const a = idleTorso[index], b = idleTorso[(index+1) % idleTorso.length];
    const sample = col => T.MathUtils.lerp(a[col], b[col], frame-index);
    const neckRotation = rotation(bones.neck);
    for (const [i, joint] of swayJoints.entries()) {
      if (!joint) continue;
      const axis = vec(sample(2*i), 0, sample(2*i+1));
      const degrees = Math.min(axis.length()*turnMotion.liveSwayGain, turnMotion.liveSwayLimitDegrees);
      if (degrees === 0) continue;
      const delta = new T.Quaternion().setFromAxisAngle(axis.normalize(), T.MathUtils.degToRad(degrees)*weight);
      joint.node.quaternion.multiply(joint.basis.clone().invert().multiply(delta).multiply(joint.basis)).normalize();
    }
    rotateWorld(bones.neck, neckRotation.multiply(rotation(bones.neck).invert()), 1);
  }

  function pose(ambient = ambientStart + t) {
    ambientTime = ambient;
    actor.quaternion.identity();
    actor.position.set(0,0,0);
    pelvis.position.copy(restPelvis);
    const screening = phase === "InspectScreen", manual = Number(backSelected);
    shownTurn = T.MathUtils.lerp(fromTurn, screening ? 1 : manual, turnProgress(t));
    shownFocus = T.MathUtils.clamp(fromFocus + (screening ? t : -t)/0.45,0,1);
    if (screening && t >= screenRelease) {
      shownTurn = T.MathUtils.lerp(1,manual,turnProgress(t-screenRelease));
      shownFocus = Math.max(0,1-(t-screenRelease)/0.45);
    }
    for (const [node, q] of rest) node.quaternion.copy(q);
    const arm = arms[variant % 2], other = arms[1-variant%2];
    const style = motion.styles[Math.floor(variant/2)];
    const impact = style.contacts.at(-1);
    const [grow,fade,endWindow] = style.window;
    const tap = reach(t,style.contacts,0.12);
    const dir = ([x,y,z]) => direction([x*arm.sign,y,z]);
    const look = envelope(t,motion.look), turn = envelope(t,motion.turn);
    const scan = envelope(t,motion.scan), eyes = envelope(t,motion.eyes);
    const lead = reach(t,style.contacts,-0.06);
    const breath = Math.sin(ambient * 1.85);
    const blink = envelope(ambient % 4.53,[2.12,2.21,2.22,2.37]);
    for (const [weights,index,base] of eyelids) weights[index] = base + (1-base)*blink;
    const swapping = phase === "AvatarChange";
    shownSecond = swapping && (t < swap.raise[1] ? swapFromSecond : !swapFromSecond);
    gltf.scene.visible = !shownSecond;
    if (secondAvatar) secondAvatar.root.visible = shownSecond;
    if (swapping) {
      open = ring = 0;
      book.visible = pen.visible = false;
      secondAvatar.reset();
      if (t < swap.raise[1]) outgoingPose(shownSecond ? secondAvatar : firstAvatar);
      return;
    }
    if (screening || phase === "TurnBack") {
      open = ring = 0;
      book.visible = pen.visible = false;
      backPose(shownTurn,shownFocus,breath);
      applyRecordedSway(ambient, smooth(shownTurn, 0, 0.035));
      blendInterruptedPose();
      return;
    }
    if (phase === "UsingNotebook") {
      open = ring = 0;
      if (t >= end) {
        book.visible = pen.visible = false;
        rotateWorld(bones.spine,new T.Quaternion().setFromAxisAngle(up.clone().cross(front).normalize(),0.013*breath),1);
        return;
      }
      writingPose();
      blendInterruptedPose();
      return;
    }
    book.visible = pen.visible = false;
    const settle = envelope(t,[impact,impact+0.26,impact+0.26,2.60]);
    const yawAxis = front.clone().cross(side).normalize().multiplyScalar(arm.sign);
    const eyeYaw = 0.32*eyes - 0.22*look;
    for (const [node,yaw,pitch,lean] of [
      [bones.spine,0.085*turn,0.055*lead+0.013*breath,-0.07*lead],
      [bones.chest,0.17*turn+0.07*lead,0.045*lead-0.035*settle,-0.035*lead],
      [bones.neck,0.12*look,0.30*look*style.gazeDown,0.025*turn],
      [bones.head,0.32*look-0.085*scan,0.70*look*style.gazeDown-0.08*settle-0.009*breath,0.04*settle],
      [bones.leftEye,eyeYaw,0,0],[bones.rightEye,eyeYaw,0,0]
    ]) {
      const q = new T.Quaternion().setFromAxisAngle(yawAxis,yaw)
        .multiply(new T.Quaternion().setFromAxisAngle(pitchAxis,pitch))
        .multiply(new T.Quaternion().setFromAxisAngle(front,lean*arm.sign));
      rotateWorld(node,q,1);
    }
    const support = envelope(t,motion.support);
    if (support > 0) {
      const [x,y,z] = style.supportWrist;
      const length = other.upperLength + other.lowerLength;
      const outward = side.clone().multiplyScalar(other.sign);
      const goal = hips.clone().addScaledVector(outward,x*length).addScaledVector(up,y*length).addScaledVector(front,z*length);
      const upperStart = other.upper.quaternion.clone(), lowerStart = other.lower.quaternion.clone();
      placeWrist(other,goal,outward.clone().addScaledVector(front,-0.7));
      other.upper.quaternion.slerp(upperStart,1-support);
      other.lower.quaternion.slerp(lowerStart,1-support);
      const [fx,fy,fz] = style.supportFingers;
      orientHand(other,direction([fx*other.sign,fy,fz]),outward.negate(),support);
    }
    contact = arm.shoulder.clone().addScaledVector(dir(style.upperTouch),0.93*arm.upperLength)
      .addScaledVector(dir(style.lowerTouch),0.93*arm.lowerLength)
      .addScaledVector(dir(motion.fingerDirection),arm.fingerLength);
    open = envelope(t,[impact,impact+grow,fade,endWindow]);
    ring = envelope(t,[0.40,0.85,impact,impact+grow]) * (1-0.70*tap);
    for (const [joint,tip,ready,touch,lag,arc] of [
      [arm.upper,arm.lower,motion.upperReady,style.upperTouch,-0.06,0.18],
      [arm.lower,arm.wrist,motion.lowerReady,style.lowerTouch,0.06,0.10]
    ]) {
      const travel = reach(t,style.contacts,lag);
      const swing = Math.sin(Math.PI*travel);
      const path = dir(ready).lerp(dir(touch),travel).addScaledVector(up,arc*swing).addScaledVector(front,0.08*swing);
      aim(joint,tip,path.normalize(),envelope(t-lag*0.5,motion.arm));
    }
    const shape = envelope(t,motion.palm);
    orientHand(arm,dir(motion.fingerDirection).addScaledVector(up,0.28*(1-tap)),dir(motion.palmNormal),shape);
    for (const {node,axis,finger} of arm.digits) {
      const curl = finger === "Index" ? 0.24*(1-tap) : finger === "Thumb" ? 0.18 : 0.82;
      node.rotateOnAxis(axis,shape*curl);
    }
    pinFingertip(arm,contact,T.MathUtils.smootherstep(tap,0.64,1));
    blendInterruptedPose();
  }

  function blendInterruptedPose() {
    if (interruptedPose && t < 0.28) {
      const keep = 1 - T.MathUtils.smootherstep(t,0,0.28);
      for (const [node,q] of interruptedPose) node.quaternion.slerp(q,keep);
      pelvis.position.lerp(interruptedPelvis,keep);
    }
  }

  function project(node) {
    const p = vec().setFromMatrixPosition(node.matrixWorld).project(camera);
    return [(1+p.x)*width/2, (1-p.y)*height/2];
  }

  function render() {
    const turnPivot = turnPivots[turnSign < 0 ? 0 : 1];
    actor.quaternion.setFromAxisAngle(vertical,turnSign*Math.PI*shownTurn);
    actor.position.copy(turnPivot).sub(turnPivot.clone().applyQuaternion(actor.quaternion));
    const swapping = phase === "AvatarChange";
    const enter = swapping ? armLift(t) : 0;
    const leave = swapping ? smooth(t,...swap.reveal) : 0;
    const covered = enter === 1 && leave === 0;
    actor.visible = !covered;
    renderer.render(scene, camera);
    actor.visible = true;
    ctx.clearRect(0,0,width,height);
    if (el("bones").checked && !covered) {
      for (const nodes of shownSecond ? secondAvatar.skeleton : skeleton) {
        const points = nodes.map(project);
        ctx.strokeStyle = nodes.includes(arms[variant%2].wrist) ? "#ffb673" : "#80e6eb";
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        points.forEach(([x,y],i) => i ? ctx.lineTo(x,y) : ctx.moveTo(x,y));
        ctx.stroke();
        for (const [x,y] of points) {
          ctx.fillStyle = "#163439";
          ctx.beginPath(); ctx.arc(x,y,2.4,0,Math.PI*2); ctx.fill(); ctx.stroke();
        }
      }
    }
    const p = contact.clone().applyMatrix4(actor.matrixWorld).project(camera);
    const x = (1+p.x)*width/2, y = (1-p.y)*height/2;
    const metre = height * camera.zoom / (camera.top-camera.bottom);
    if (ring > 0.01) {
      ctx.save();
      ctx.strokeStyle = "#7ff9da"; ctx.globalAlpha = Math.sqrt(ring);
      ctx.lineWidth = Math.max(1,Math.min(3,metre*0.004));
      ctx.beginPath(); ctx.arc(x,y,metre*(0.012+0.022*ring),0,Math.PI*2); ctx.stroke();
      ctx.restore();
    }
    if (open > 0.01) {
      const w = 0.32*metre*open, h = 0.20*metre*open;
      const left = x-w/2, top = y-h;
      ctx.save();
      ctx.globalAlpha = open;
      ctx.fillStyle = "rgba(10,22,25,.75)"; ctx.strokeStyle = "#7ff9da";
      ctx.lineWidth = Math.max(1, Math.min(3, metre*0.004));
      ctx.beginPath(); ctx.roundRect(left,top,w,h,Math.min(3,h/2)); ctx.fill(); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(left,top+h*.27); ctx.lineTo(left+w,top+h*.27); ctx.stroke();
      ctx.beginPath(); ctx.arc(left+w*.1,top+h*.14,ctx.lineWidth,0,Math.PI*2); ctx.fillStyle = ctx.strokeStyle; ctx.fill();
      ctx.restore();
    }
    if (enter > leave) drawSwapPanel(enter,leave);
  }

  function show() {
    pose();
    el("variant").textContent = phase === "AvatarChange" ? (t < swap.raise[0] ? "Присед с поворотом" : t < swap.raise[1] ? "Подъём из приседа" : t < swap.reveal[0] ? "Смена модели" : shownSecond ? "Модель B" : "Модель A")
      : phase === "TurnBack" ? (backSelected ? "Спиной" : "Лицом")
      : phase === "InspectScreen" ? (t < turnSeconds ? "Поворот к монитору" : t < screenRelease ? "Осмотр" : "Возврат в позу")
      : phase === "UsingNotebook" ? "Запись в книжке" : (variant % 2 ? "Правая" : "Левая") + " рука · " +
      (variant >= 2 ? "два нажатия" : "одно нажатие");
    el("time").value = t;
    el("clock").value = t.toFixed(2) + " с";
    el("play").textContent = playing ? "Пауза" : "Пуск";
    render();
  }
  function frame(now) {
    const next = T.MathUtils.clamp((now-started)/1000,0,end);
    if (phase === "AvatarChange" && t < swap.raise[1] && next >= swap.raise[1]) {
      t = swap.raise[1];
      started = now - t*1000;
    } else t = next;
    playing = t < end;
    show();
    if (playing) raf = requestAnimationFrame(frame);
    else if (!reducedMotion.matches) {
      let lastPaint = now;
      const idle = stamp => {
        if (stamp-lastPaint >= 32) {
          pose(ambientStart + end + (stamp-now)/1000);
          render();
          lastPaint = stamp;
        }
        raf = requestAnimationFrame(idle);
      };
      raf = requestAnimationFrame(idle);
    }
  }
  function play(from) {
    cancelAnimationFrame(raf);
    t = from; started = performance.now() - t*1000; playing = true;
    show();
    raf = requestAnimationFrame(frame);
  }
  function resize() {
    width = canvas.clientWidth; height = canvas.clientHeight;
    if (!width || !height) return;
    renderer.setSize(width,height,false);
    const half = Math.max(frameHeight/2, 0.80*height/width);
    camera.top = half; camera.bottom = -half;
    camera.right = half*width/height; camera.left = -camera.right;
    camera.updateProjectionMatrix();
    const ratio = renderer.getPixelRatio();
    overlay.width = Math.round(width*ratio); overlay.height = Math.round(height*ratio);
    ctx.setTransform(ratio,0,0,ratio,0,0);
    render();
  }
  resize();
  new ResizeObserver(resize).observe(el("stage"));
  orbit.addEventListener("change", render);
  el("bones").onchange = render;
  el("time").max = end;
  el("time").oninput = () => { cancelAnimationFrame(raf); playing = false; t = Number(el("time").value); show(); };
  el("play").onclick = () => {
    if (playing) { cancelAnimationFrame(raf); playing = false; show(); }
    else if (t >= end) {
      interruptedPose = null;
      ambientStart = ambientTime;
      chooseTurnStyle();
      play(0);
    } else play(t);
  };
  window.addEventListener("agent-task", event => {
    const next = event.detail?.phase;
    if (!["LaunchingApp","UsingNotebook","TurnBack","InspectScreen","AvatarChange"].includes(next)) return;
    if (next === "AvatarChange" && !secondAvatar) return;
    fromTurn = shownTurn;
    fromFocus = shownFocus;
    phase = next;
    if (phase === "AvatarChange") {
      swapFromSecond = shownSecond;
      backSelected = false;
      fromTurn = fromFocus = 0;
    }
    if (phase === "TurnBack") backSelected = !backSelected;
    chooseTurnStyle();
    if (phase === "UsingNotebook") handSurfaces ??= findHandSurfaces(arms[0].wrist);
    const titles = {LaunchingApp:"Открытие окна",UsingNotebook:"Записная книжка",AvatarChange:"Смена модели",
      TurnBack:backSelected ? "Поворот спиной" : "Поворот лицом",InspectScreen:"Осмотр экрана"};
    end = {LaunchingApp:motion.look[3],UsingNotebook:notebook.look[3],TurnBack:turnSeconds,AvatarChange:swap.reveal[1],
      InspectScreen:screenRelease+turnSeconds}[phase];
    el("time").max = end;
    el("title").textContent = titles[phase];
    el("back").textContent = backSelected ? "Лицом" : "Спиной";
    el("back").setAttribute("aria-pressed",String(backSelected));
    ambientStart = ambientTime;
    interruptedPelvis = pelvis.position.clone();
    interruptedPose = new Map(driven.map(node => [node,node.quaternion.clone()]));
    if (phase === "LaunchingApp") variant = (variant + 1 + Math.floor(Math.random()*3)) % 4;
    play(0);
  });
  el("open").onclick = () => window.dispatchEvent(new CustomEvent("agent-task", {detail:{phase:"LaunchingApp"}}));
  el("note").onclick = () => window.dispatchEvent(new CustomEvent("agent-task",{detail:{phase:"UsingNotebook"}}));
  el("back").onclick = () => window.dispatchEvent(new CustomEvent("agent-task",{detail:{phase:"TurnBack"}}));
  el("screen").onclick = () => window.dispatchEvent(new CustomEvent("agent-task",{detail:{phase:"InspectScreen"}}));
  el("welcome").onclick = () => window.dispatchEvent(new CustomEvent("agent-task",{detail:{phase:"AvatarChange"}}));
  for (const id of ["open","note","back","screen","play","time"]) el(id).disabled = false;
  loadSecondAvatar().catch(error => {
    el("status").textContent = "Смена модели недоступна: " + error.message;
  });
  el("status").textContent = "";
  if (reducedMotion.matches) {
    const style = motion.styles[Math.floor(variant/2)];
    t = style.contacts.at(-1) + style.window[0]; show();
  }
  else play(0);
}

start().catch(error => { el("status").textContent = "Не удалось открыть демо: " + error.message; });
